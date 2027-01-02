//! Bounded child-process lifecycle primitives for KSZ Desktop.
//!
//! This crate intentionally does not invoke a shell, modify Windows services,
//! install drivers, or change network configuration. Engine-specific adapters
//! must provide explicit executable paths and argument lists.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
pub mod windows_job;

/// How a process became visible to KSZ. Discovery alone never grants stop rights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessOwnership {
    /// Spawned by this KSZ runtime and retained as a child handle.
    Owned,
    /// Existing process whose identity and supported control channel were verified.
    AttachedVerified,
    /// Discovered process that KSZ cannot safely claim or control.
    Foreign,
}

/// Stable-enough process instance evidence for race-resistant attachment.
///
/// PID alone is never an identity: Windows may reuse it after a process exits.
/// The platform adapter must obtain the creation timestamp from the OS and a
/// canonical executable path from the process handle, then re-check both before
/// any control operation. This value does not itself grant stop permission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessIdentity {
    pub pid: u32,
    /// OS-reported process creation time in 100-nanosecond ticks since the
    /// Windows epoch. Kept opaque so platform code owns timestamp conversion.
    pub creation_time_100ns: u64,
    /// Canonical executable path obtained from the process handle.
    pub executable: PathBuf,
}

impl ProcessIdentity {
    /// Returns true only when all identity components still match.
    pub fn identifies_same_instance(&self, observed: &Self) -> bool {
        self.pid == observed.pid
            && self.creation_time_100ns == observed.creation_time_100ns
            && self.executable == observed.executable
    }
}

/// Stop authorization is deliberately conservative by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopPermission {
    /// Only a process launched and owned by this KSZ runtime may be stopped.
    OwnedOnly,
    /// Also allow stopping a verified attached instance after an explicit user action.
    ExplicitlyAllowVerifiedAttached,
}

/// A process observation. This record is not proof of ownership by itself;
/// the adapter must validate executable identity and retain the evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRecord {
    pub pid: u32,
    pub executable: PathBuf,
    pub ownership: ProcessOwnership,
}

impl ProcessRecord {
    pub fn may_stop(&self, permission: StopPermission) -> bool {
        match (self.ownership, permission) {
            (ProcessOwnership::Owned, _) => true,
            (
                ProcessOwnership::AttachedVerified,
                StopPermission::ExplicitlyAllowVerifiedAttached,
            ) => true,
            (ProcessOwnership::AttachedVerified | ProcessOwnership::Foreign, _) => false,
        }
    }
}

/// Immutable launch description. Arguments are passed directly to the process;
/// they are never interpreted by a command shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessSpec {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub working_directory: Option<PathBuf>,
    pub environment: BTreeMap<OsString, OsString>,
    pub clear_environment: bool,
}

impl ProcessSpec {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            working_directory: None,
            environment: BTreeMap::new(),
            clear_environment: false,
        }
    }

    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    pub fn working_directory(mut self, path: impl Into<PathBuf>) -> Self {
        self.working_directory = Some(path.into());
        self
    }

    pub fn environment(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.environment.insert(key.into(), value.into());
        self
    }

    pub fn clear_environment(mut self, clear: bool) -> Self {
        self.clear_environment = clear;
        self
    }

    pub fn spawn(&self) -> io::Result<ManagedProcess> {
        if self.program.as_os_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "process executable path is empty",
            ));
        }

        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if let Some(directory) = &self.working_directory {
            command.current_dir(directory);
        }
        if self.clear_environment {
            command.env_clear();
        }
        command.envs(&self.environment);

        let child = command.spawn()?;
        Ok(ManagedProcess { child })
    }

    /// Spawn the executable in a dedicated Windows console window.
    #[cfg(windows)]
    pub fn spawn_console(&self) -> io::Result<ManagedProcess> {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

        if self.program.as_os_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "process executable path is empty",
            ));
        }

        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NEW_CONSOLE);
        if let Some(directory) = &self.working_directory {
            command.current_dir(directory);
        }
        if self.clear_environment {
            command.env_clear();
        }
        command.envs(&self.environment);

        let child = command.spawn()?;
        Ok(ManagedProcess { child })
    }
}

/// Owned handle to a child process. Dropping this value does not terminate the
/// child; callers must explicitly stop it and retain ownership until confirmed.
#[derive(Debug)]
pub struct ManagedProcess {
    child: Child,
}

impl ManagedProcess {
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Assign this KSZ-owned child to a private Windows Job Object.
    ///
    /// Keep the returned job alive for the lifetime of the process. Closing
    /// the job terminates processes assigned to it. Assignment can fail when
    /// Windows job nesting or process policy disallows it.
    #[cfg(windows)]
    pub fn assign_to_job(&self) -> io::Result<windows_job::WindowsJob> {
        windows_job::WindowsJob::assign(self)
    }

    #[cfg(windows)]
    pub(crate) fn raw_process_handle(&self) -> *mut std::ffi::c_void {
        use std::os::windows::io::AsRawHandle;
        self.child.as_raw_handle()
    }

    /// Returns the exit status if the process has exited, otherwise no status.
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    /// Waits up to timeout for natural exit, subject to scheduler and OS latency.
    pub fn wait_for_exit(&mut self, timeout: Duration) -> io::Result<Option<ExitStatus>> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self.try_wait()? {
                return Ok(Some(status));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            thread::sleep(
                Duration::from_millis(20).min(deadline.saturating_duration_since(Instant::now())),
            );
        }
    }

    /// Waits for natural exit, then force-kills if the grace period expires.
    pub fn terminate(&mut self, grace_period: Duration) -> io::Result<ExitStatus> {
        if let Some(status) = self.wait_for_exit(grace_period)? {
            return Ok(status);
        }
        self.child.kill()?;
        self.child.wait()
    }
}

/// Which redirected stream produced a child-process output chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessOutputStream {
    Stdout,
    Stderr,
}

/// Raw bytes emitted by a child process. The UI/logger owns decoding so invalid
/// UTF-8 from third-party BAT scripts cannot crash the process supervisor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOutputChunk {
    pub stream: ProcessOutputStream,
    pub bytes: Vec<u8>,
}

/// A child process with stdout/stderr drained on dedicated reader threads.
///
/// The channel is bounded to prevent unbounded memory growth. Callers must
/// continuously drain output with `try_recv_output`; when full, readers apply
/// backpressure to the child rather than dropping diagnostics.
#[derive(Debug)]
pub struct ManagedOutputProcess {
    child: Child,
    output: std::sync::mpsc::Receiver<ProcessOutputChunk>,
}

impl ProcessSpec {
    /// Spawn a child with stdout/stderr captured as raw byte chunks.
    ///
    /// No shell is inserted implicitly: callers must explicitly choose a
    /// command interpreter (for example cmd.exe) and provide its arguments.
    pub fn spawn_with_output(&self) -> io::Result<ManagedOutputProcess> {
        if self.program.as_os_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "process executable path is empty",
            ));
        }

        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(directory) = &self.working_directory {
            command.current_dir(directory);
        }
        if self.clear_environment {
            command.env_clear();
        }
        command.envs(&self.environment);

        let mut child = command.spawn()?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("child stdout pipe was not created"))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| io::Error::other("child stderr pipe was not created"))?;
        let (sender, output) = std::sync::mpsc::sync_channel(128);

        let stdout_sender = sender.clone();
        let stdout_thread = match thread::Builder::new()
            .name("ksz-child-stdout".into())
            .spawn(move || {
                use std::io::Read;
                let mut reader = stdout;
                let mut buffer = [0u8; 4096];
                loop {
                    match reader.read(&mut buffer) {
                        Ok(0) | Err(_) => break,
                        Ok(length) => {
                            if stdout_sender
                                .send(ProcessOutputChunk {
                                    stream: ProcessOutputStream::Stdout,
                                    bytes: buffer[..length].to_vec(),
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                    }
                }
            }) {
            Ok(handle) => handle,
            Err(error) => {
                // The child is already running; do not orphan it if its reader
                // thread cannot be created.
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };

        if let Err(error) = thread::Builder::new()
            .name("ksz-child-stderr".into())
            .spawn(move || {
                use std::io::Read;
                let mut reader = stderr;
                let mut buffer = [0u8; 4096];
                loop {
                    match reader.read(&mut buffer) {
                        Ok(0) | Err(_) => break,
                        Ok(length) => {
                            if sender
                                .send(ProcessOutputChunk {
                                    stream: ProcessOutputStream::Stderr,
                                    bytes: buffer[..length].to_vec(),
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                    }
                }
            })
        {
            // Close the receiver before joining so a blocked sender can exit.
            let _ = child.kill();
            let _ = child.wait();
            drop(output);
            let _ = stdout_thread.join();
            return Err(error);
        }

        Ok(ManagedOutputProcess { child, output })
    }
}

impl ManagedOutputProcess {
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Assign this KSZ-owned child to a private Windows Job Object.
    #[cfg(windows)]
    pub fn assign_to_job(&self) -> io::Result<windows_job::WindowsJob> {
        use std::os::windows::io::AsRawHandle;
        windows_job::WindowsJob::assign_handle(self.child.as_raw_handle())
    }

    /// Return the next available output chunk without blocking.
    pub fn try_recv_output(&self) -> Result<ProcessOutputChunk, std::sync::mpsc::TryRecvError> {
        self.output.try_recv()
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    pub fn terminate(&mut self, grace_period: Duration) -> io::Result<ExitStatus> {
        let deadline = Instant::now() + grace_period;
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        self.child.kill()?;
        self.child.wait()
    }
}

#[cfg(all(test, unix))]
mod output_tests {
    use super::*;

    #[test]
    fn captured_process_output_preserves_stdout_and_stderr() {
        let spec =
            ProcessSpec::new("/bin/sh").args(["-c", "printf 'out-line'; printf 'err-line' >&2"]);
        let mut process = spec.spawn_with_output().unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        loop {
            loop {
                match process.try_recv_output() {
                    Ok(chunk) => match chunk.stream {
                        ProcessOutputStream::Stdout => stdout.extend(chunk.bytes),
                        ProcessOutputStream::Stderr => stderr.extend(chunk.bytes),
                    },
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        while process.try_wait().unwrap().is_none() {
                            assert!(
                                Instant::now() < deadline,
                                "child process did not exit after closing its output streams"
                            );
                            thread::sleep(Duration::from_millis(5));
                        }
                        assert_eq!(stdout, b"out-line");
                        assert_eq!(stderr, b"err-line");
                        return;
                    }
                }
            }
            assert!(
                Instant::now() < deadline,
                "child process/output readers did not finish"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_spec_keeps_arguments_separate() {
        let spec = ProcessSpec::new("mihomo.exe")
            .arg("-f")
            .arg("profiles/user config.yaml")
            .environment("KSZ_MODE", "vpn-only");

        assert_eq!(spec.args.len(), 2);
        assert_eq!(spec.args[0], OsString::from("-f"));
        assert_eq!(spec.args[1], OsString::from("profiles/user config.yaml"));
        assert_eq!(
            spec.environment.get(&OsString::from("KSZ_MODE")),
            Some(&OsString::from("vpn-only"))
        );
    }

    #[test]
    fn process_identity_rejects_reused_pid_with_new_creation_time() {
        let original = ProcessIdentity {
            pid: 900,
            creation_time_100ns: 1000,
            executable: PathBuf::from("C:/KSZ/mihomo.exe"),
        };
        let reused_pid = ProcessIdentity {
            pid: 900,
            creation_time_100ns: 2000,
            executable: PathBuf::from("C:/KSZ/mihomo.exe"),
        };
        assert!(!original.identifies_same_instance(&reused_pid));
    }

    #[test]
    fn process_identity_rejects_same_pid_and_time_with_different_image() {
        let original = ProcessIdentity {
            pid: 901,
            creation_time_100ns: 1000,
            executable: PathBuf::from("C:/KSZ/mihomo.exe"),
        };
        let replaced_image = ProcessIdentity {
            pid: 901,
            creation_time_100ns: 1000,
            executable: PathBuf::from("C:/Flowseal/winws2.exe"),
        };
        assert!(!original.identifies_same_instance(&replaced_image));
    }

    #[test]
    fn process_identity_accepts_exact_instance_match() {
        let identity = ProcessIdentity {
            pid: 902,
            creation_time_100ns: 1234,
            executable: PathBuf::from("C:/KSZ/mihomo.exe"),
        };
        assert!(identity.identifies_same_instance(&identity.clone()));
    }

    #[test]
    fn stop_permission_never_allows_foreign_processes() {
        let foreign = ProcessRecord {
            pid: 42,
            executable: PathBuf::from("C:/tools/winws2.exe"),
            ownership: ProcessOwnership::Foreign,
        };
        assert!(!foreign.may_stop(StopPermission::OwnedOnly));
        assert!(!foreign.may_stop(StopPermission::ExplicitlyAllowVerifiedAttached));
    }

    #[test]
    fn attached_process_requires_explicit_stop_permission() {
        let attached = ProcessRecord {
            pid: 43,
            executable: PathBuf::from("C:/tools/mihomo.exe"),
            ownership: ProcessOwnership::AttachedVerified,
        };
        assert!(!attached.may_stop(StopPermission::OwnedOnly));
        assert!(attached.may_stop(StopPermission::ExplicitlyAllowVerifiedAttached));
    }

    #[test]
    fn owned_process_can_be_stopped_by_default_policy() {
        let owned = ProcessRecord {
            pid: 44,
            executable: PathBuf::from("C:/KSZ/mihomo.exe"),
            ownership: ProcessOwnership::Owned,
        };
        assert!(owned.may_stop(StopPermission::OwnedOnly));
    }

    #[test]
    fn empty_executable_is_rejected() {
        let spec = ProcessSpec::new(PathBuf::new());
        let error = spec.spawn().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}
