//! Read-only Windows process identity inspection.
//!
//! The adapter requests query-only access. It never suspends, terminates,
//! assigns, or otherwise changes the inspected process.

use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use ksz_process::ProcessIdentity;

const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const IMAGE_PATH_CAPACITY: usize = 32_768;

type Handle = *mut c_void;
type Bool = i32;

#[repr(C)]
struct FileTime {
    low_date_time: u32,
    high_date_time: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(desired_access: u32, inherit_handle: Bool, process_id: u32) -> Handle;
    fn GetProcessTimes(
        process: Handle,
        creation_time: *mut FileTime,
        exit_time: *mut FileTime,
        kernel_time: *mut FileTime,
        user_time: *mut FileTime,
    ) -> Bool;
    fn QueryFullProcessImageNameW(
        process: Handle,
        flags: u32,
        image_name: *mut u16,
        size: *mut u32,
    ) -> Bool;
    fn CloseHandle(object: Handle) -> Bool;
}

struct ProcessHandle(Handle);

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        // Closing our query handle does not affect the target process.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Read the OS creation timestamp and canonical executable path for a PID.
///
/// The process is opened with PROCESS_QUERY_LIMITED_INFORMATION only. The
/// returned identity is evidence, not authorization to stop or modify it.
pub fn inspect_process_identity(pid: u32) -> io::Result<ProcessIdentity> {
    if pid == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "PID 0 is not a valid inspectable process",
        ));
    }

    let raw_handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if raw_handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    let handle = ProcessHandle(raw_handle);

    let mut creation = FileTime {
        low_date_time: 0,
        high_date_time: 0,
    };
    let mut exit = FileTime {
        low_date_time: 0,
        high_date_time: 0,
    };
    let mut kernel = FileTime {
        low_date_time: 0,
        high_date_time: 0,
    };
    let mut user = FileTime {
        low_date_time: 0,
        high_date_time: 0,
    };

    let times_ok =
        unsafe { GetProcessTimes(handle.0, &mut creation, &mut exit, &mut kernel, &mut user) };
    if times_ok == 0 {
        return Err(io::Error::last_os_error());
    }
    let creation_time_100ns =
        ((creation.high_date_time as u64) << 32) | creation.low_date_time as u64;

    let mut image_buffer = vec![0u16; IMAGE_PATH_CAPACITY];
    let mut image_length = image_buffer.len() as u32;
    let image_ok = unsafe {
        QueryFullProcessImageNameW(handle.0, 0, image_buffer.as_mut_ptr(), &mut image_length)
    };
    if image_ok == 0 {
        return Err(io::Error::last_os_error());
    }
    image_buffer.truncate(image_length as usize);
    let image_path = PathBuf::from(std::ffi::OsString::from_wide(&image_buffer));
    let executable = std::fs::canonicalize(image_path)?;

    Ok(ProcessIdentity {
        pid,
        creation_time_100ns,
        executable,
    })
}

/// Re-open the PID and compare fresh OS evidence immediately before control.
/// A missing process, access failure, PID reuse, or image-path change is an
/// error/false result; callers must not continue with a stale observation.
pub fn revalidate_process_identity(expected: &ProcessIdentity) -> io::Result<bool> {
    let observed = inspect_process_identity(expected.pid)?;
    Ok(expected.identifies_same_instance(&observed))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_pid_zero_without_opening_a_process() {
        let error = inspect_process_identity(0).expect_err("PID zero must be rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn inspects_and_revalidates_the_current_process_instance() {
        let pid = std::process::id();
        let identity = inspect_process_identity(pid).expect("inspect current process");

        assert_eq!(identity.pid, pid);
        assert!(identity.executable.is_absolute());
        assert!(
            revalidate_process_identity(&identity).expect("revalidate current process"),
            "the current process identity must still match"
        );
    }

    #[test]
    fn revalidation_rejects_stale_creation_time() {
        let mut stale = inspect_process_identity(std::process::id())
            .expect("inspect current process");
        stale.creation_time_100ns = stale.creation_time_100ns.wrapping_add(1);

        assert!(
            !revalidate_process_identity(&stale).expect("revalidate stale identity"),
            "a stale creation timestamp must invalidate the observation"
        );
    }
}
