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
-pub mod windows_process;
-#[cfg(windows)]
 pub mod windows_job;
+#[cfg(windows)]
+pub mod windows_process;
 
 /// How a process became visible to KSZ. Discovery alone never grants stop rights.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum ProcessOwnership {
