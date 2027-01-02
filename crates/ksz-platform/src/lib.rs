//! Read-only platform discovery primitives for KSZ Desktop.
//!
//! The crate owns OS-specific discovery and inspection APIs. The initial
//! implementation is deliberately read-only: it does not control services,
//! terminate processes, install drivers, or mutate network configuration.

pub mod profile_store;

#[cfg(windows)]
pub mod windows_process;

#[cfg(windows)]
pub mod windows_service;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// A Flowseal installation found by inspecting its on-disk layout.
///
/// Presence of a driver file does not prove that the driver is installed or
/// running. Presence of an executable does not prove process ownership.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowsealInstallation {
    /// Canonical installation root supplied to the probe.
    pub root: PathBuf,
    /// Canonical path to `winws2.exe`.
    pub executable: PathBuf,
    /// Optional driver file found on disk; not service state.
    pub windivert_driver: Option<PathBuf>,
    /// Optional WinDivert DLL found on disk.
    pub windivert_library: Option<PathBuf>,
    /// Existing strategy/list directories, reported without modifying them.
    pub data_directories: Vec<PathBuf>,
    /// Batch files found under the installation root; discovery never executes them.
    pub batch_scripts: Vec<FlowsealBatchScript>,
    /// Executable size in bytes.
    pub executable_size: u64,
}

/// A discovered Flowseal BAT script. Paths are kept relative for safe display
/// and are resolved against the detected installation root only at launch time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowsealBatchScript {
    pub relative_path: PathBuf,
    pub size_bytes: u64,
}

/// Read-only Flowseal installation probe.
#[derive(Debug, Default, Clone, Copy)]
pub struct FlowsealProbe;

impl FlowsealProbe {
    /// Inspect one candidate root. Returns `Ok(None)` when the directory
    /// exists but no supported `winws2.exe` layout is found.
    pub fn inspect(root: impl AsRef<Path>) -> io::Result<Option<FlowsealInstallation>> {
        let root = root.as_ref();
        let metadata = match fs::metadata(root) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if !metadata.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Flowseal candidate root is not a directory",
            ));
        }

        let canonical_root = fs::canonicalize(root)?;
        let executable = [
            canonical_root.join("winws2.exe"),
            canonical_root.join("bin").join("winws2.exe"),
        ]
        .into_iter()
        .find(|candidate| candidate.is_file());

        let Some(executable) = executable else {
            return Ok(None);
        };
        let executable = fs::canonicalize(executable)?;
        let executable_size = fs::metadata(&executable)?.len();

        let windivert_driver = find_file(&canonical_root, &["WinDivert64.sys", "WinDivert.sys"])?;
        let windivert_library = find_file(&canonical_root, &["WinDivert.dll", "WinDivert64.dll"])?;

        let mut data_directories = Vec::new();
        for name in ["lists", "strategies", "files"] {
            let path = canonical_root.join(name);
            if path.is_dir() {
                data_directories.push(fs::canonicalize(path)?);
            }
        }

        let batch_scripts = discover_batch_scripts(&canonical_root)?;

        Ok(Some(FlowsealInstallation {
            root: canonical_root,
            executable,
            windivert_driver,
            windivert_library,
            data_directories,
            batch_scripts,
            executable_size,
        }))
    }

    /// Resolve a previously discovered script immediately before launch.
    ///
    /// The path is canonicalized again to reject stale entries, traversal,
    /// symlink escapes, and files that were replaced after discovery.
    pub fn resolve_batch_script(
        installation: &FlowsealInstallation,
        script: &FlowsealBatchScript,
    ) -> io::Result<PathBuf> {
        if script.relative_path.as_os_str().is_empty()
            || script.relative_path.is_absolute()
            || script.relative_path.components().any(|component| {
                matches!(
                    component,
                    std::path::Component::ParentDir
                        | std::path::Component::RootDir
                        | std::path::Component::Prefix(_)
                )
            })
            || !script
                .relative_path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("bat"))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid Flowseal batch script path",
            ));
        }

        let candidate = installation.root.join(&script.relative_path);
        let canonical = fs::canonicalize(candidate)?;
        if !canonical.starts_with(&installation.root) || !canonical.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Flowseal batch script escaped its installation root",
            ));
        }
        Ok(canonical)
    }

    /// Inspect several user-supplied roots. Missing or unsupported roots are
    /// skipped; inaccessible roots return an error rather than being hidden.
    pub fn discover<I, P>(roots: I) -> io::Result<Vec<FlowsealInstallation>>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        let mut found = Vec::new();
        for root in roots {
            if let Some(installation) = Self::inspect(root)? {
                found.push(installation);
            }
        }
        Ok(found)
    }
}

fn discover_batch_scripts(root: &Path) -> io::Result<Vec<FlowsealBatchScript>> {
    let mut pending = vec![root.to_path_buf()];
    let mut scripts = Vec::new();
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                continue;
            }
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file()
                && path
                    .extension()
                    .and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("bat"))
            {
                let relative_path = path
                    .strip_prefix(root)
                    .map_err(|_| {
                        io::Error::new(io::ErrorKind::InvalidData, "script escaped Flowseal root")
                    })?
                    .to_path_buf();
                scripts.push(FlowsealBatchScript {
                    size_bytes: entry.metadata()?.len(),
                    relative_path,
                });
            }
        }
    }
    scripts.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(scripts)
}

fn find_file(root: &Path, names: &[&str]) -> io::Result<Option<PathBuf>> {
    for directory in [root.to_path_buf(), root.join("bin")] {
        for name in names {
            let candidate = directory.join(name);
            if candidate.is_file() {
                return fs::canonicalize(candidate).map(Some);
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock before unix epoch")
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "ksz-platform-flowseal-{}-{nonce}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create test directory");
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn detects_supported_root_layout_without_mutating_it() {
        let temp = TestDirectory::new();
        let executable = temp.0.join("bin").join("winws2.exe");
        let driver = temp.0.join("bin").join("WinDivert64.sys");
        let lists = temp.0.join("lists");
        fs::create_dir_all(executable.parent().unwrap()).unwrap();
        fs::create_dir_all(&lists).unwrap();
        fs::write(&executable, b"test executable").unwrap();
        fs::write(&driver, b"test driver").unwrap();
        fs::write(lists.join("user-hosts.txt"), b"example.org").unwrap();

        let installation = FlowsealProbe::inspect(&temp.0)
            .unwrap()
            .expect("installation should be detected");

        assert_eq!(
            installation.executable_size,
            b"test executable".len() as u64
        );
        assert!(installation.windivert_driver.is_some());
        assert_eq!(installation.data_directories.len(), 1);
        assert!(lists.join("user-hosts.txt").exists());
    }

    #[test]
    fn discovers_all_bat_scripts_recursively_without_executing_them() {
        let temp = TestDirectory::new();
        fs::write(temp.0.join("winws2.exe"), b"test executable").unwrap();
        let nested = temp.0.join("bin").join("strategies");
        fs::create_dir_all(&nested).unwrap();
        fs::write(temp.0.join("start.bat"), b"@echo off").unwrap();
        fs::write(nested.join("general.BAT"), b"@echo off").unwrap();
        fs::write(nested.join("notes.txt"), b"not a script").unwrap();

        let installation = FlowsealProbe::inspect(&temp.0)
            .unwrap()
            .expect("installation should be detected");

        let paths: Vec<_> = installation
            .batch_scripts
            .iter()
            .map(|script| script.relative_path.to_string_lossy().replace('\\', "/"))
            .collect();
        assert_eq!(paths, vec!["bin/strategies/general.BAT", "start.bat"]);
        assert!(installation
            .batch_scripts
            .iter()
            .all(|script| script.size_bytes > 0));
        assert!(temp.0.join("start.bat").is_file());
    }

    #[test]
    fn resolves_only_discovered_batch_scripts_inside_flowseal_root() {
        let temp = TestDirectory::new();
        fs::write(temp.0.join("winws2.exe"), b"test executable").unwrap();
        fs::write(temp.0.join("start.bat"), b"@echo off").unwrap();
        let installation = FlowsealProbe::inspect(&temp.0)
            .unwrap()
            .expect("installation should be detected");
        let script = installation.batch_scripts.first().unwrap();

        let resolved = FlowsealProbe::resolve_batch_script(&installation, script).unwrap();
        assert_eq!(
            resolved,
            fs::canonicalize(temp.0.join("start.bat")).unwrap()
        );
    }

    #[test]
    fn rejects_batch_script_path_traversal() {
        let temp = TestDirectory::new();
        fs::write(temp.0.join("winws2.exe"), b"test executable").unwrap();
        let installation = FlowsealProbe::inspect(&temp.0)
            .unwrap()
            .expect("installation should be detected");
        let traversal = FlowsealBatchScript {
            relative_path: PathBuf::from("../outside.bat"),
            size_bytes: 0,
        };

        let error = FlowsealProbe::resolve_batch_script(&installation, &traversal)
            .expect_err("traversal must be rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn unsupported_directory_is_not_reported_as_an_installation() {
        let temp = TestDirectory::new();
        assert_eq!(FlowsealProbe::inspect(&temp.0).unwrap(), None);
    }

    #[test]
    fn missing_root_is_ignored() {
        let temp = TestDirectory::new();
        let missing = temp.0.join("missing");
        assert_eq!(FlowsealProbe::inspect(missing).unwrap(), None);
    }

    #[test]
    fn a_file_is_rejected_as_a_candidate_root() {
        let temp = TestDirectory::new();
        let file = temp.0.join("not-a-directory");
        fs::write(&file, b"x").unwrap();
        let error = FlowsealProbe::inspect(file).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn discovery_returns_all_matching_roots() {
        let temp = TestDirectory::new();
        let first = temp.0.join("first");
        let second = temp.0.join("second");
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();
        fs::write(first.join("winws2.exe"), b"one").unwrap();
        fs::write(second.join("winws2.exe"), b"two").unwrap();

        let found = FlowsealProbe::discover([first, second]).unwrap();
        assert_eq!(found.len(), 2);
    }
}
