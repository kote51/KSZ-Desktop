//! Windows Job Object containment for KSZ-owned child processes.
//!
//! The job is created privately by KSZ and configured to terminate assigned
//! processes when its last handle is closed. Assignment uses the retained
//! process handle from std::process::Child, not a PID lookup, avoiding PID
//! reuse races. Call immediately after spawn: descendants created before
//! assignment are not retroactively contained.

use std::io;
use std::ptr;

use crate::ManagedProcess;

type Handle = *mut std::ffi::c_void;
type Bool = i32;

const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;

#[repr(C)]
#[derive(Default)]
struct BasicLimitInformation {
    per_process_user_time_limit: i64,
    per_job_user_time_limit: i64,
    limit_flags: u32,
    minimum_working_set_size: usize,
    maximum_working_set_size: usize,
    active_process_limit: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
}

#[repr(C)]
#[derive(Default)]
struct IoCounters {
    read_operation_count: u64,
    write_operation_count: u64,
    other_operation_count: u64,
    read_transfer_count: u64,
    write_transfer_count: u64,
    other_transfer_count: u64,
}

#[repr(C)]
#[derive(Default)]
struct ExtendedLimitInformation {
    basic_limit_information: BasicLimitInformation,
    io_info: IoCounters,
    process_memory_limit: usize,
    job_memory_limit: usize,
    peak_process_memory_used: usize,
    peak_job_memory_used: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attributes: *const std::ffi::c_void, name: *const u16) -> Handle;
    fn SetInformationJobObject(
        job: Handle,
        info_class: i32,
        info: *const std::ffi::c_void,
        info_len: u32,
    ) -> Bool;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> Bool;
    fn CloseHandle(object: Handle) -> Bool;
}

/// A private Job Object containing a KSZ-owned process.
///
/// Dropping the final job handle terminates assigned processes by design.
/// Never use this type for discovered or foreign processes.
#[derive(Debug)]
pub struct WindowsJob {
    handle: Handle,
}

impl WindowsJob {
    /// Create a kill-on-close job and assign the retained KSZ child handle.
    pub fn assign(process: &ManagedProcess) -> io::Result<Self> {
        let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }

        let job = Self { handle };
        let mut limits = ExtendedLimitInformation::default();
        limits.basic_limit_information.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

        let configured = unsafe {
            SetInformationJobObject(
                job.handle,
                JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                &limits as *const _ as *const std::ffi::c_void,
                std::mem::size_of::<ExtendedLimitInformation>() as u32,
            )
        };
        if configured == 0 {
            return Err(io::Error::last_os_error());
        }

        let assigned =
            unsafe { AssignProcessToJobObject(job.handle, process.raw_process_handle()) };
        if assigned == 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(job)
    }
}

impl Drop for WindowsJob {
    fn drop(&mut self) {
        // Closing this private job intentionally terminates only its members.
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}
