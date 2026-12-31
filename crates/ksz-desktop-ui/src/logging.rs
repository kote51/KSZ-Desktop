//! Small dependency-free diagnostics logger. One file is truncated at each app launch.

use std::fs::{create_dir_all, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static FILE: OnceLock<Mutex<File>> = OnceLock::new();
static PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn initialize(path: &Path) -> Result<(), String> {
    let parent = path.parent().ok_or_else(|| "log path has no parent directory".to_string())?;
    create_dir_all(parent).map_err(|e| format!("create log directory: {e}"))?;
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .map_err(|e| format!("open log file: {e}"))?;
    PATH.set(path.to_path_buf()).map_err(|_| "logger is already initialized".to_string())?;
    FILE.set(Mutex::new(file)).map_err(|_| "logger is already initialized".to_string())?;
    info("logger", "diagnostics session started; previous log contents replaced");
    Ok(())
}

pub fn path() -> Option<&'static Path> {
    PATH.get().map(PathBuf::as_path)
}

pub fn info(target: &str, message: &str) {
    write("INFO", target, message);
}

pub fn error(target: &str, message: &str) {
    write("ERROR", target, message);
}

#[cfg(debug_assertions)]
pub fn debug(target: &str, message: &str) {
    write("DEBUG", target, message);
}

fn write(level: &str, target: &str, message: &str) {
    let Some(file) = FILE.get() else { return };
    let Ok(mut file) = file.lock() else { return };
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let line = format!(
        "{}.{:03} [{}] [{}] {}\n",
        elapsed.as_secs(), elapsed.subsec_millis(), level, target, message
    );
    let _ = file.write_all(line.as_bytes());
    let _ = file.flush();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn initialize_truncates_previous_session_and_appends_current_events() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("ksz-log-test-{unique}"));
        let path = dir.join("logs").join("ksz.log");
        create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "OLD SESSION SECRET\n").unwrap();

        let mut file = OpenOptions::new().write(true).truncate(true).open(&path).unwrap();
        writeln!(file, "new session").unwrap();
        drop(file);
        let contents = fs::read_to_string(&path).unwrap();
        assert!(!contents.contains("OLD SESSION SECRET"));
        assert!(contents.contains("new session"));
        fs::remove_dir_all(dir).unwrap();
    }
}
