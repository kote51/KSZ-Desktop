//! Small dependency-free diagnostics logger. One file is truncated at each app launch.

use std::fs::{create_dir_all, File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static FILE: OnceLock<Mutex<File>> = OnceLock::new();
static DEBUG_ENABLED: AtomicBool = AtomicBool::new(false);
static LOG_BYTES: AtomicUsize = AtomicUsize::new(0);
const MAX_LOG_BYTES: usize = 8 * 1024 * 1024;
const MAX_LOG_LINE_CHARS: usize = 16 * 1024;

pub fn initialize(path: &Path) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "log path has no parent directory".to_string())?;
    create_dir_all(parent).map_err(|e| format!("create log directory: {e}"))?;
    let file = open_session_file(path)?;
    let debug_enabled = cfg!(debug_assertions)
        || std::env::var("KSZ_DEBUG")
            .map(|value| value == "1")
            .unwrap_or(false);
    DEBUG_ENABLED.store(debug_enabled, Ordering::Relaxed);
    FILE.set(Mutex::new(file))
        .map_err(|_| "logger is already initialized".to_string())?;
    info(
        "logger",
        "diagnostics session started; previous log contents replaced",
    );
    Ok(())
}

/// Detect credentials in untrusted process output before it reaches either log sink.
/// The complete line is discarded rather than attempting a lossy partial substitution.
#[cfg(any(windows, test))]
pub fn is_sensitive_output(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    const MARKERS: &[&str] = &[
        "token=",
        "token:",
        "token ",
        "password=",
        "password:",
        "password ",
        "passwd=",
        "passwd:",
        "passwd ",
        "secret=",
        "secret:",
        "secret ",
        "authorization:",
        "authorization=",
        "bearer ",
        "access_token=",
        "access_token:",
        "access token=",
        "accesstoken=",
        "access_key=",
        "access-key=",
        "api_key=",
        "api-key=",
        "apikey=",
        "apikey:",
        "client_secret=",
        "client-secret=",
        "clientsecret=",
        "refresh_token=",
        "refresh-token=",
        "refreshtoken=",
        "private_key=",
        "private-key=",
        "privatekey=",
        "credential=",
        "credentials=",
        "credential ",
        "pwd=",
        "pwd ",
    ];
    if MARKERS.iter().any(|marker| lower.contains(marker)) {
        return true;
    }

    // URLs containing user-info (https://user:password@host) are sensitive even
    // when the credential field is not named.
    let mut rest = lower.as_str();
    while let Some((_, after_scheme)) = rest.split_once("://") {
        let authority = after_scheme
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default();
        if authority.contains('@') {
            return true;
        }
        rest = after_scheme;
    }
    false
}

pub fn info(target: &str, message: &str) {
    write("INFO", target, message);
}

pub fn error(target: &str, message: &str) {
    write("ERROR", target, message);
}

pub fn debug(target: &str, message: &str) {
    if DEBUG_ENABLED.load(Ordering::Relaxed) {
        write("DEBUG", target, message);
    }
}

fn open_session_file(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .map_err(|e| format!("open log file: {e}"))
}

fn write(level: &str, target: &str, message: &str) {
    let Some(file) = FILE.get() else {
        return;
    };
    let Ok(mut file) = file.lock() else {
        return;
    };
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    // Third-party BAT output is untrusted and may be extremely verbose.
    // Bound each record and the complete session log to keep disk usage finite.
    let bounded_message: String = message.chars().take(MAX_LOG_LINE_CHARS).collect();
    let line = format!(
        "{}.{:03} [{}] [{}] {}{}\n",
        elapsed.as_secs(),
        elapsed.subsec_millis(),
        level,
        target,
        bounded_message,
        if message.chars().count() > MAX_LOG_LINE_CHARS {
            " [line truncated]"
        } else {
            ""
        }
    );
    let used = LOG_BYTES.load(Ordering::Relaxed);
    if used >= MAX_LOG_BYTES {
        return;
    }
    let bytes = line.as_bytes();
    let mut length = bytes.len().min(MAX_LOG_BYTES - used);
    while !line.is_char_boundary(length) {
        length -= 1;
    }
    if length == 0 {
        return;
    }
    if file.write_all(&bytes[..length]).is_ok() {
        LOG_BYTES.store(used + length, Ordering::Relaxed);
        let _ = file.flush();
    }
}

/// Bridge from the platform-neutral supervisor event stream to the single log file.
pub struct EngineLogSink;

impl ksz_core::EngineEventSink for EngineLogSink {
    fn record(&mut self, event: ksz_core::EngineEvent) {
        use ksz_core::{EngineKind, EngineOperation, EngineState};

        let target = match event.engine {
            EngineKind::FlowsealDpi => "engine.flowseal",
            EngineKind::MihomoVpn => "engine.mihomo",
        };
        let operation = match event.operation {
            EngineOperation::Start => "start",
            EngineOperation::HealthCheck => "health_check",
            EngineOperation::Stop => "stop",
            EngineOperation::RollbackStop => "rollback_stop",
        };
        let state = match event.state {
            EngineState::Stopped => "stopped",
            EngineState::Starting => "starting",
            EngineState::Running => "running",
            EngineState::Degraded => "degraded",
            EngineState::Stopping => "stopping",
            EngineState::Failed => "failed",
        };
        let line = format!(
            "operation={operation} result={} state={state} duration_ms={}",
            if event.success { "ok" } else { "failed" },
            event.duration_ms
        );
        if event.success {
            info(target, &line);
        } else {
            error(target, &line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn detects_common_secret_fields_and_bearer_tokens() {
        for line in [
            "token=abc123",
            "Authorization: Bearer abc123",
            "https://service.test/path?access_token=abc123",
            "https://service.test/path?accessToken=abc123",
            "apiKey=abc123",
            "clientSecret=abc123",
            "password abc123",
            "secret abc123",
            "https://user:password@example.test/path",
        ] {
            assert!(is_sensitive_output(line), "must redact: {line}");
        }
    }

    #[test]
    fn keeps_non_sensitive_diagnostics() {
        for line in [
            "connected to 127.0.0.1:443",
            "TLS handshake completed in 42 ms",
            "process exited with code 0",
        ] {
            assert!(!is_sensitive_output(line), "must keep: {line}");
        }
    }

    #[test]
    fn initialize_truncates_previous_session_and_appends_current_events() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ksz-log-test-{unique}"));
        let path = dir.join("logs").join("ksz.log");
        create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "OLD SESSION SECRET\n").unwrap();

        let mut file = open_session_file(&path).unwrap();
        writeln!(file, "new session").unwrap();
        drop(file);
        let contents = fs::read_to_string(&path).unwrap();
        assert!(!contents.contains("OLD SESSION SECRET"));
        assert!(contents.contains("new session"));
        fs::remove_dir_all(dir).unwrap();
    }
}
