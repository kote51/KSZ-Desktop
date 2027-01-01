//! Read-only Windows Service Control Manager inspection.
//!
//! This module can query service status only. It never starts, stops,
//! configures, creates, deletes, or changes a service.

use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStrExt;

type Handle = *mut c_void;
type Bool = i32;

const SC_MANAGER_CONNECT: u32 = 0x0001;
const SERVICE_QUERY_STATUS: u32 = 0x0004;
const SC_STATUS_PROCESS_INFO: u32 = 0;

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ServiceStatusProcess {
    service_type: u32,
    current_state: u32,
    controls_accepted: u32,
    win32_exit_code: u32,
    service_specific_exit_code: u32,
    check_point: u32,
    wait_hint: u32,
    process_id: u32,
    service_flags: u32,
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenSCManagerW(machine_name: *const u16, database_name: *const u16, access: u32) -> Handle;
    fn OpenServiceW(manager: Handle, service_name: *const u16, access: u32) -> Handle;
    fn QueryServiceStatusEx(
        service: Handle,
        info_level: u32,
        buffer: *mut u8,
        buffer_size: u32,
        bytes_needed: *mut u32,
    ) -> Bool;
    fn CloseServiceHandle(handle: Handle) -> Bool;
}

struct ScHandle(Handle);

impl Drop for ScHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = CloseServiceHandle(self.0);
            }
        }
    }
}

/// Query-only snapshot of a Windows service's current SCM state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsServiceStatus {
    /// SCM state code: 1 stopped, 2 start-pending, 3 stop-pending,
    /// 4 running, 5 continue-pending, 6 pause-pending, 7 paused.
    pub state: u32,
    /// PID reported by SCM; zero when the service has no process.
    pub process_id: u32,
    pub win32_exit_code: u32,
    pub service_specific_exit_code: u32,
}

/// Read a service's current status using SERVICE_QUERY_STATUS only.
///
/// This does not prove that a process belongs to KSZ and grants no right to
/// stop or otherwise control it.
pub fn inspect_service_status(name: &str) -> io::Result<WindowsServiceStatus> {
    if name.trim().is_empty() || name.contains('\0') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid service name",
        ));
    }

    let mut service_name: Vec<u16> = std::ffi::OsStr::new(name).encode_wide().collect();
    service_name.push(0);

    let manager =
        unsafe { OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT) };
    if manager.is_null() {
        return Err(io::Error::last_os_error());
    }
    let manager = ScHandle(manager);

    let service = unsafe { OpenServiceW(manager.0, service_name.as_ptr(), SERVICE_QUERY_STATUS) };
    if service.is_null() {
        return Err(io::Error::last_os_error());
    }
    let service = ScHandle(service);

    let mut status = ServiceStatusProcess::default();
    let mut bytes_needed = 0u32;
    let ok = unsafe {
        QueryServiceStatusEx(
            service.0,
            SC_STATUS_PROCESS_INFO,
            &mut status as *mut _ as *mut u8,
            std::mem::size_of::<ServiceStatusProcess>() as u32,
            &mut bytes_needed,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }

    Ok(WindowsServiceStatus {
        state: status.current_state,
        process_id: status.process_id,
        win32_exit_code: status.win32_exit_code,
        service_specific_exit_code: status.service_specific_exit_code,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_service_name() {
        let error = inspect_service_status(" ").expect_err("empty service name must fail");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn rejects_embedded_nul_in_service_name() {
        let error = inspect_service_status("EventLog\0ignored")
            .expect_err("embedded NUL must fail");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn queries_a_known_windows_service_without_mutating_it() {
        let status = inspect_service_status("EventLog").expect("query Windows Event Log service");
        assert!((1..=7).contains(&status.state));
    }
}
