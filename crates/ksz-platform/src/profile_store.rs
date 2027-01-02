//! Persistent, bounded local storage for user-managed network profiles.
//!
//! Profile metadata is deliberately separate from configuration contents. The
//! store never logs or parses configuration secrets; validation belongs to the
//! selected engine (Mihomo Core in a later milestone).

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const FORMAT_VERSION: &str = "1";
const MAX_CONFIG_BYTES: u64 = 4 * 1024 * 1024;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub updated_unix_secs: u64,
    pub config_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct ProfileStore {
    root: PathBuf,
}

impl ProfileStore {
    /// Open or create a store at an application-data location.
    pub fn open(root: impl AsRef<Path>) -> io::Result<Self> {
        fs::create_dir_all(root.as_ref())?;
        let root = fs::canonicalize(root)?;
        if !fs::metadata(&root)?.is_dir() {
            return Err(invalid("profile root is not a directory"));
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Import a configuration as an opaque file. Engine validation is separate.
    pub fn import(&self, name: &str, config: &[u8]) -> io::Result<Profile> {
        validate_name(name)?;
        validate_config(config)?;
        let id = new_id();
        let directory = self.root.join(&id);
        fs::create_dir(&directory)?;
        let result = (|| {
            write_atomic(&directory.join("config.yaml"), config)?;
            let profile = Profile {
                id: id.clone(),
                name: name.to_owned(),
                updated_unix_secs: now_secs(),
                config_bytes: config.len() as u64,
            };
            write_metadata(&directory, &profile)?;
            Ok(profile)
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(&directory);
        }
        result
    }

    pub fn list(&self) -> io::Result<Vec<Profile>> {
        let mut profiles = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if !kind.is_dir() || kind.is_symlink() {
                continue;
            }
            let id = entry.file_name().to_string_lossy().into_owned();
            if !valid_id(&id) {
                continue;
            }
            profiles.push(read_metadata(&entry.path(), &id)?);
        }
        profiles.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        Ok(profiles)
    }

    pub fn read_config(&self, id: &str) -> io::Result<Vec<u8>> {
        let directory = self.profile_dir(id)?;
        let path = safe_file(&directory, "config.yaml")?;
        let metadata = fs::metadata(&path)?;
        if metadata.len() > MAX_CONFIG_BYTES {
            return Err(invalid("profile configuration exceeds size limit"));
        }
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        fs::File::open(path)?
            .take(MAX_CONFIG_BYTES + 1)
            .read_to_end(&mut bytes)?;
        validate_config(&bytes)?;
        Ok(bytes)
    }

    pub fn update_config(&self, id: &str, config: &[u8]) -> io::Result<Profile> {
        validate_config(config)?;
        let directory = self.profile_dir(id)?;
        let mut profile = read_metadata(&directory, id)?;
        write_atomic(&directory.join("config.yaml"), config)?;
        profile.config_bytes = config.len() as u64;
        profile.updated_unix_secs = now_secs();
        write_metadata(&directory, &profile)?;
        Ok(profile)
    }

    pub fn rename(&self, id: &str, name: &str) -> io::Result<Profile> {
        validate_name(name)?;
        let directory = self.profile_dir(id)?;
        let mut profile = read_metadata(&directory, id)?;
        profile.name = name.to_owned();
        profile.updated_unix_secs = now_secs();
        write_metadata(&directory, &profile)?;
        Ok(profile)
    }

    pub fn duplicate(&self, id: &str, name: &str) -> io::Result<Profile> {
        let config = self.read_config(id)?;
        self.import(name, &config)
    }

    pub fn export_to(&self, id: &str, destination: impl AsRef<Path>) -> io::Result<()> {
        let config = self.read_config(id)?;
        let destination = destination.as_ref();
        if destination.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "export destination already exists",
            ));
        }
        let parent = destination
            .parent()
            .ok_or_else(|| invalid("export destination has no parent"))?;
        if !parent.is_dir() {
            return Err(invalid("export destination parent does not exist"));
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)?;
        if let Err(error) = file.write_all(&config).and_then(|_| file.sync_all()) {
            let _ = fs::remove_file(destination);
            return Err(error);
        }
        Ok(())
    }

    pub fn delete(&self, id: &str) -> io::Result<()> {
        let directory = self.profile_dir(id)?;
        // Canonicalize again immediately before deletion; never recurse outside root.
        let canonical = fs::canonicalize(&directory)?;
        if canonical.parent() != Some(self.root.as_path()) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "profile directory escaped store",
            ));
        }
        fs::remove_dir_all(canonical)
    }

    fn profile_dir(&self, id: &str) -> io::Result<PathBuf> {
        if !valid_id(id) {
            return Err(invalid("invalid profile id"));
        }
        let candidate = self.root.join(id);
        let metadata = fs::symlink_metadata(&candidate)?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "profile path is not a real directory",
            ));
        }
        let canonical = fs::canonicalize(candidate)?;
        if canonical.parent() != Some(self.root.as_path()) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "profile path escaped store",
            ));
        }
        Ok(canonical)
    }
}

fn write_metadata(directory: &Path, profile: &Profile) -> io::Result<()> {
    let encoded_name = hex_encode(profile.name.as_bytes());
    let contents = format!(
        "version={FORMAT_VERSION}\nid={}\nname_hex={}\nupdated={}\nconfig_bytes={}\n",
        profile.id, encoded_name, profile.updated_unix_secs, profile.config_bytes
    );
    write_atomic(&directory.join("profile.meta"), contents.as_bytes())
}

fn read_metadata(directory: &Path, expected_id: &str) -> io::Result<Profile> {
    let path = safe_file(directory, "profile.meta")?;
    let text = fs::read_to_string(path)?;
    let mut version = None;
    let mut id = None;
    let mut name = None;
    let mut updated = None;
    let mut config_bytes = None;
    for line in text.lines() {
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| invalid("malformed profile metadata"))?;
        match key {
            "version" => version = Some(value),
            "id" => id = Some(value),
            "name_hex" => name = Some(value),
            "updated" => {
                updated = Some(
                    value
                        .parse::<u64>()
                        .map_err(|_| invalid("invalid update timestamp"))?,
                )
            }
            "config_bytes" => {
                config_bytes = Some(
                    value
                        .parse::<u64>()
                        .map_err(|_| invalid("invalid config size"))?,
                )
            }
            _ => return Err(invalid("unknown profile metadata field")),
        }
    }
    if version != Some(FORMAT_VERSION) || id != Some(expected_id) {
        return Err(invalid("unsupported or mismatched profile metadata"));
    }
    let name = String::from_utf8(hex_decode(
        name.ok_or_else(|| invalid("missing profile name"))?,
    )?)
    .map_err(|_| invalid("profile name is not UTF-8"))?;
    validate_name(&name)?;
    let config_bytes = config_bytes.ok_or_else(|| invalid("missing config size"))?;
    if config_bytes > MAX_CONFIG_BYTES {
        return Err(invalid("profile configuration exceeds size limit"));
    }
    Ok(Profile {
        id: expected_id.to_owned(),
        name,
        updated_unix_secs: updated.ok_or_else(|| invalid("missing update timestamp"))?,
        config_bytes,
    })
}

fn safe_file(directory: &Path, name: &str) -> io::Result<PathBuf> {
    let path = directory.join(name);
    let metadata = fs::symlink_metadata(&path)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "profile file is not a regular file",
        ));
    }
    let canonical = fs::canonicalize(path)?;
    if canonical.parent() != Some(directory) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "profile file escaped directory",
        ));
    }
    Ok(canonical)
}

fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid("file path has no parent"))?;
    let nonce = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let temporary = parent.join(format!(".ksz-tmp-{}-{nonce}", std::process::id()));
    let result = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);
        replace_file(&temporary, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
#[cfg(not(windows))]
fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(source, destination)
}

#[cfg(windows)]
fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "Kernel32")]
    extern "system" {
        fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    }
    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    let result = unsafe {
        MoveFileExW(
            source.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn validate_name(name: &str) -> io::Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.len() > 120
        || trimmed
            .chars()
            .any(|character| character.is_control() || matches!(character, '/' | '\\'))
    {
        return Err(invalid(
            "profile name must be 1-120 bytes and contain no path separators or control characters",
        ));
    }
    Ok(())
}

fn validate_config(config: &[u8]) -> io::Result<()> {
    if config.is_empty() || config.len() as u64 > MAX_CONFIG_BYTES {
        return Err(invalid("configuration must be between 1 byte and 4 MiB"));
    }
    if std::str::from_utf8(config).is_err() {
        return Err(invalid("configuration must be UTF-8"));
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn new_id() -> String {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let counter = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    format!(
        "{:016x}{:016x}",
        time ^ ((std::process::id() as u64) << 32),
        counter
    )
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn hex_decode(value: &str) -> io::Result<Vec<u8>> {
    if value.len() % 2 != 0 {
        return Err(invalid("invalid hex metadata"));
    }
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = (pair[0] as char)
                .to_digit(16)
                .ok_or_else(|| invalid("invalid hex metadata"))?;
            let low = (pair[1] as char)
                .to_digit(16)
                .ok_or_else(|| invalid("invalid hex metadata"))?;
            Ok(((high << 4) | low) as u8)
        })
        .collect()
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_ID: AtomicU64 = AtomicU64::new(1);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "ksz-profile-store-{}-{}",
                std::process::id(),
                TEST_ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn imports_lists_renames_duplicates_and_deletes() {
        let temp = Temp::new();
        let store = ProfileStore::open(&temp.0).unwrap();
        let first = store.import("Home", b"mixed-port: 7890\n").unwrap();
        assert_eq!(
            store.read_config(&first.id).unwrap(),
            b"mixed-port: 7890\n"
        );
        assert_eq!(store.list().unwrap().len(), 1);
        let renamed = store.rename(&first.id, "Primary").unwrap();
        assert_eq!(renamed.name, "Primary");
        let copy = store.duplicate(&first.id, "Backup").unwrap();
        assert_eq!(
            store.read_config(&copy.id).unwrap(),
            store.read_config(&first.id).unwrap()
        );
        store.delete(&first.id).unwrap();
        assert_eq!(store.list().unwrap().len(), 1);
    }

    #[test]
    fn update_is_persisted_and_export_refuses_overwrite() {
        let temp = Temp::new();
        let store = ProfileStore::open(&temp.0).unwrap();
        let profile = store.import("Test", b"a: 1").unwrap();
        store.update_config(&profile.id, b"a: 2").unwrap();
        assert_eq!(store.read_config(&profile.id).unwrap(), b"a: 2");
        let export = temp.0.join("export.yaml");
        store.export_to(&profile.id, &export).unwrap();
        assert_eq!(fs::read(&export).unwrap(), b"a: 2");
        assert_eq!(
            store.export_to(&profile.id, &export).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
    }

    #[test]
    fn rejects_traversal_invalid_names_and_oversized_configs() {
        let temp = Temp::new();
        let store = ProfileStore::open(&temp.0).unwrap();
        assert!(store.read_config("../outside").is_err());
        assert!(store.import("../bad", b"x").is_err());
        assert!(store
            .import("ok", &vec![b'x'; MAX_CONFIG_BYTES as usize + 1])
            .is_err());
    }

    #[test]
    fn rejects_symlink_profile_directories() {
        #[cfg(unix)]
        {
            let temp = Temp::new();
            let store = ProfileStore::open(&temp.0).unwrap();
            let outside = temp.0.join("outside");
            fs::create_dir(&outside).unwrap();
            let id = "0123456789abcdef0123456789abcdef";
            std::os::unix::fs::symlink(&outside, store.root().join(id)).unwrap();
            assert_eq!(
                store.read_config(id).unwrap_err().kind(),
                io::ErrorKind::PermissionDenied
            );
        }
    }
}
