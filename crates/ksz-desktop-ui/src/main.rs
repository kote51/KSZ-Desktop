#![cfg_attr(windows, windows_subsystem = "windows")]

mod logging;

#[cfg(windows)]
#[rustfmt::skip]
mod windows_app {
    use crate::logging;
    use ksz_process::{ManagedOutputProcess, ManagedProcess, ProcessOutputStream, ProcessSpec};
    use ksz_process::windows_job::WindowsJob;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::{Mutex, OnceLock};
    use std::sync::atomic::{AtomicBool, Ordering};

    type Handle = *mut c_void;
    type WParam = usize;
    type LParam = isize;
    type LResult = isize;

    const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const SS_LEFT: u32 = 0x0000;
    const SS_CENTER: u32 = 0x0001;
    const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;
    const WM_DESTROY: u32 = 0x0002;
    const WM_COMMAND: u32 = 0x0111;
    const WM_TIMER: u32 = 0x0113;
    const FLOWSEAL_POLL_TIMER: usize = 1;
    const TELEMETRY_TIMER: usize = 2;
    const WM_CTLCOLORSTATIC: u32 = 0x0138;
    const WM_CTLCOLORBTN: u32 = 0x0135;
    const WM_CTLCOLOREDIT: u32 = 0x0133;
    const WM_CTLCOLORLISTBOX: u32 = 0x0134;
    const SW_SHOW: i32 = 5;
    const SW_HIDE: i32 = 0;
    const BS_PUSHBUTTON: u32 = 0x0000;
    const BS_AUTOCHECKBOX: u32 = 0x0003;
    const BS_FLAT: u32 = 0x8000;
    const BM_GETCHECK: u32 = 0x00F0;
    const BM_SETCHECK: u32 = 0x00F1;
    const BST_CHECKED: usize = 1;
    const WS_TABSTOP: u32 = 0x0001_0000;
    const WS_VSCROLL: u32 = 0x0020_0000;
    const ES_MULTILINE: u32 = 0x0004;
    const ES_AUTOVSCROLL: u32 = 0x0040;
    const ES_READONLY: u32 = 0x0800;
    const EM_SETSEL: u32 = 0x00B1;
    const EM_REPLACESEL: u32 = 0x00C2;
    const EM_LIMITTEXT: u32 = 0x00C5;
    const CBS_DROPDOWNLIST: u32 = 0x0003;
    const CB_ADDSTRING: u32 = 0x0143;
    const CB_GETCURSEL: u32 = 0x0147;
    const CB_RESETCONTENT: u32 = 0x014B;
    const CB_SETCURSEL: u32 = 0x014E;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const WS_BORDER: u32 = 0x0080;
    const FW_NORMAL: i32 = 400;
    const FW_SEMIBOLD: i32 = 600;
    const FW_BOLD: i32 = 700;

    const COLOR_BG: u32 = 0x001B_1A18;
    const COLOR_SIDEBAR: u32 = 0x0022_211F;
    const COLOR_PANEL: u32 = 0x002B_2926;
    const COLOR_PANEL_ALT: u32 = 0x0032_302C;
    const COLOR_TEXT: u32 = 0x00F2_EDE5;
    const COLOR_MUTED: u32 = 0x00A9_A49B;
    const COLOR_ACCENT: u32 = 0x00D6_8B45;
    const COLOR_GREEN: u32 = 0x007A_CB91;
    const COLOR_AMBER: u32 = 0x006C_B7E8;

    static mut BRUSH_BG: Handle = null_mut();
    static mut BRUSH_SIDEBAR: Handle = null_mut();
    static mut BRUSH_PANEL: Handle = null_mut();
    static mut BRUSH_PANEL_ALT: Handle = null_mut();
    static mut FONT_TITLE: Handle = null_mut();
    static mut FONT_HEADING: Handle = null_mut();
    static mut FONT_BODY: Handle = null_mut();
    static mut FONT_SMALL: Handle = null_mut();
    static mut CURRENT_PAGE: usize = 0;
    static mut MAIN_WINDOW: Handle = null_mut();
    static mut ENGINE_STATUS_LABEL: Handle = null_mut();
    static mut FLOWSEAL_STATUS_LABEL: Handle = null_mut();
    static mut DPI_STATUS_LABEL: Handle = null_mut();
    static mut MIHOMO_STATUS_LABEL: Handle = null_mut();
    type EngineProcessSnapshot = Result<[Option<u32>; 3], String>;
    type CachedEngineProcessSnapshot = Option<(std::time::Instant, EngineProcessSnapshot)>;
    static ENGINE_PROCESS_SNAPSHOT: OnceLock<Mutex<CachedEngineProcessSnapshot>> = OnceLock::new();
    static mut NETWORK_GRAPH_LABEL: Handle = null_mut();
    static mut NETWORK_RATE_LABEL: Handle = null_mut();
    static mut ANIMATION_FRAME: usize = 0;
    static NETWORK_HISTORY: OnceLock<Mutex<Vec<u64>>> = OnceLock::new();
    static NETWORK_PREVIOUS: OnceLock<Mutex<Option<(u64, std::time::Instant)>>> = OnceLock::new();
    static mut PAGE_OVERVIEW: Handle = null_mut();
    static mut PAGE_PROFILES: Handle = null_mut();
    static mut PAGE_SUBSCRIPTIONS: Handle = null_mut();
    static mut PAGE_DIAGNOSTICS: Handle = null_mut();
    static mut PAGE_SETTINGS: Handle = null_mut();
    static mut DIAGNOSTICS_OPEN_BUTTON: Handle = null_mut();
    static mut LOG_DIR_PTR: *const u16 = null();
    static mut FLOWSEAL_CONSOLE_CHECKBOX: Handle = null_mut();
    static mut RESOURCE_SAVER_CHECKBOX: Handle = null_mut();
    static RESOURCE_SAVER_ENABLED: AtomicBool = AtomicBool::new(false);
    static RESOURCE_SAVER_PREF_PATH: OnceLock<std::path::PathBuf> = OnceLock::new();
    static mut FLOWSEAL_SCRIPT_COMBO: Handle = null_mut();
    static mut FLOWSEAL_VALIDATE_BUTTON: Handle = null_mut();
    static mut FLOWSEAL_LAUNCH_BUTTON: Handle = null_mut();
    static mut FLOWSEAL_SERVICE_MENU_BUTTON: Handle = null_mut();
    static mut FLOWSEAL_LOG_VIEW: Handle = null_mut();
    static FLOWSEAL_OUTPUT_BUFFERS: OnceLock<Mutex<(Vec<u8>, Vec<u8>)>> = OnceLock::new();
    static FLOWSEAL_SCRIPT_CHOICES: OnceLock<Mutex<Vec<(ksz_platform::FlowsealInstallation, ksz_platform::FlowsealBatchScript)>>> = OnceLock::new();
    static FLOWSEAL_CONSOLE_PREF_PATH: OnceLock<std::path::PathBuf> = OnceLock::new();
    static FLOWSEAL_EMBEDDED_PROCESS: OnceLock<Mutex<Option<ManagedOutputProcess>>> = OnceLock::new();
    static FLOWSEAL_CONSOLE_PROCESS: OnceLock<Mutex<Option<ManagedProcess>>> = OnceLock::new();
    static FLOWSEAL_SERVICE_MENU_TARGET: OnceLock<Mutex<Option<(std::path::PathBuf, std::path::PathBuf)>>> = OnceLock::new();
    static FLOWSEAL_PROCESS_JOBS: OnceLock<Mutex<Vec<(u32, WindowsJob)>>> = OnceLock::new();
    static PROFILE_STORE: OnceLock<ksz_platform::profile_store::ProfileStore> = OnceLock::new();
    static PROFILE_ITEMS: OnceLock<Mutex<Vec<ksz_platform::profile_store::Profile>>> = OnceLock::new();
    static mut PROFILE_COMBO: Handle = null_mut();
    static mut PROFILE_STATUS_LABEL: Handle = null_mut();
    static mut PROFILE_IMPORT_PATH: Handle = null_mut();
    static mut PROFILE_BROWSE_BUTTON: Handle = null_mut();

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct OpenFileNameW {
        struct_size: u32,
        owner: Handle,
        instance: Handle,
        filter: *const u16,
        custom_filter: *mut u16,
        max_custom_filter: u32,
        filter_index: u32,
        file: *mut u16,
        max_file: u32,
        file_title: *mut u16,
        max_file_title: u32,
        initial_dir: *const u16,
        title: *const u16,
        flags: u32,
        file_offset: u16,
        file_extension: u16,
        default_extension: *const u16,
        custom_data: isize,
        hook: Option<unsafe extern "system" fn(Handle, u32, WParam, LParam) -> u32>,
        template_name: *const u16,
        reserved: *mut c_void,
        reserved_value: u32,
        flags_ex: u32,
    }

    #[repr(C)]
    struct Message {
        hwnd: Handle,
        message: u32,
        w_param: WParam,
        l_param: LParam,
        time: u32,
        point: Point,
        private: u32,
    }

    type WindowProc = Option<unsafe extern "system" fn(Handle, u32, WParam, LParam) -> LResult>;

    #[repr(C)]
    struct WindowClassW {
        style: u32,
        wnd_proc: WindowProc,
        class_extra: i32,
        window_extra: i32,
        instance: Handle,
        icon: Handle,
        cursor: Handle,
        background: Handle,
        menu_name: *const u16,
        class_name: *const u16,
    }

    #[link(name = "comdlg32")]
    unsafe extern "system" {
        fn GetOpenFileNameW(file_name: *mut OpenFileNameW) -> i32;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassW(class: *const WindowClassW) -> u16;
        fn CreateWindowExW(
            ex_style: u32, class_name: *const u16, window_name: *const u16,
            style: u32, x: i32, y: i32, width: i32, height: i32,
            parent: Handle, menu: Handle, instance: Handle, param: *mut c_void,
        ) -> Handle;
        fn DefWindowProcW(hwnd: Handle, message: u32, w_param: WParam, l_param: LParam) -> LResult;
        fn ShowWindow(hwnd: Handle, command: i32) -> i32;
        fn UpdateWindow(hwnd: Handle) -> i32;
        fn GetMessageW(message: *mut Message, hwnd: Handle, min: u32, max: u32) -> i32;
        fn TranslateMessage(message: *const Message) -> i32;
        fn DispatchMessageW(message: *const Message) -> LResult;
        fn PostQuitMessage(exit_code: i32);
        fn SetTimer(hwnd: Handle, timer_id: usize, interval_ms: u32, callback: Option<unsafe extern "system" fn(Handle, u32, usize, u32)>) -> usize;
        fn KillTimer(hwnd: Handle, timer_id: usize) -> i32;
        fn GetDlgCtrlID(hwnd: Handle) -> i32;
        fn GetParent(hwnd: Handle) -> Handle;
        fn GetDlgItem(hwnd: Handle, id: i32) -> Handle;
        fn SetWindowTextW(hwnd: Handle, text: *const u16) -> i32;
        fn GetWindowTextLengthW(hwnd: Handle) -> i32;
        fn GetWindowTextW(hwnd: Handle, text: *mut u16, max_count: i32) -> i32;
        fn InvalidateRect(hwnd: Handle, rect: *const c_void, erase: i32) -> i32;
        fn SendMessageW(hwnd: Handle, message: u32, w_param: WParam, l_param: LParam) -> LResult;
        fn EnableWindow(hwnd: Handle, enable: i32) -> i32;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn SetTextColor(dc: Handle, color: u32) -> u32;
        fn SetBkColor(dc: Handle, color: u32) -> u32;
        fn CreateFontW(
            height: i32, width: i32, escapement: i32, orientation: i32, weight: i32,
            italic: u32, underline: u32, strike_out: u32, charset: u32,
            output_precision: u32, clip_precision: u32, quality: u32,
            pitch_and_family: u32, face: *const u16,
        ) -> Handle;
        fn CreateSolidBrush(color: u32) -> Handle;
    }

    #[link(name = "uxtheme")]
    unsafe extern "system" {
        fn SetWindowTheme(hwnd: Handle, app_name: *const u16, id_list: *const u16) -> i32;
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct MibIpStats {
        forwarding: u32, default_ttl: u32, in_receives: u32, in_header_errors: u32,
        in_address_errors: u32, forward_datagrams: u32, in_unknown_protocols: u32,
        in_discards: u32, in_delivers: u32, out_requests: u32, routing_discards: u32,
        out_discards: u32, out_no_routes: u32, reassembly_timeout: u32,
        reassembly_required: u32, reassembly_ok: u32, reassembly_failures: u32,
        fragmentation_ok: u32, fragmentation_failures: u32, fragmentation_creates: u32,
        interface_count: u32, address_count: u32, route_count: u32,
    }

    #[link(name = "iphlpapi")]
    unsafe extern "system" {
        fn GetIpStatisticsEx(statistics: *mut MibIpStats, family: u32) -> u32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(module_name: *const u16) -> Handle;
        fn MultiByteToWideChar(
            code_page: u32,
            flags: u32,
            input: *const u8,
            input_len: i32,
            output: *mut u16,
            output_len: i32,
        ) -> i32;
    }

    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

    const CP_ACP: u32 = 0;
    const CP_OEMCP: u32 = 1;

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(hwnd: Handle, operation: *const u16, file: *const u16,
            parameters: *const u16, directory: *const u16, show_command: i32) -> Handle;
        fn IsUserAnAdmin() -> i32;
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn color_for(id: i32) -> (u32, u32, Handle) {
        unsafe {
            match id {
                1..=9 | 100 => (COLOR_MUTED, COLOR_SIDEBAR, BRUSH_SIDEBAR),
                122..=127 | 106..=107 => (COLOR_TEXT, COLOR_PANEL_ALT, BRUSH_PANEL_ALT),
                101..=105 | 110..=114 | 120..=168 => (COLOR_TEXT, COLOR_PANEL, BRUSH_PANEL),
                20 => (COLOR_MUTED, COLOR_BG, BRUSH_BG),
                21 => (COLOR_TEXT, COLOR_BG, BRUSH_BG),
                22 => (COLOR_MUTED, COLOR_BG, BRUSH_BG),
                30..=32 => (COLOR_TEXT, COLOR_PANEL, BRUSH_PANEL),
                40 | 41 => (COLOR_GREEN, COLOR_PANEL_ALT, BRUSH_PANEL_ALT),
                42 | 45..=47 => (COLOR_AMBER, COLOR_PANEL_ALT, BRUSH_PANEL_ALT),
                43 => (COLOR_ACCENT, COLOR_BG, BRUSH_BG),
                44 => (COLOR_MUTED, COLOR_BG, BRUSH_BG),
                50 | 51 => (COLOR_TEXT, COLOR_PANEL_ALT, BRUSH_PANEL_ALT),
                60 => (COLOR_MUTED, COLOR_BG, BRUSH_BG),
                61 => (COLOR_ACCENT, COLOR_BG, BRUSH_BG),
                _ => (COLOR_TEXT, COLOR_BG, BRUSH_BG),
            }
        }
    }

    unsafe fn apply_control_colors(hwnd: Handle, message: u32, w_param: WParam, l_param: LParam) -> Option<LResult> {
        let id = GetDlgCtrlID(l_param as Handle);
        match message {
            WM_CTLCOLORBTN => {
                let (foreground, background, brush) = if (300..=304).contains(&id) {
                    if (id - 300) as usize == CURRENT_PAGE {
                        (COLOR_ACCENT, COLOR_PANEL_ALT, BRUSH_PANEL_ALT)
                    } else {
                        (COLOR_MUTED, COLOR_SIDEBAR, BRUSH_SIDEBAR)
                    }
                } else if matches!(id, 502 | 503) {
                    (COLOR_ACCENT, COLOR_PANEL_ALT, BRUSH_PANEL_ALT)
                } else {
                    (COLOR_TEXT, COLOR_PANEL_ALT, BRUSH_PANEL_ALT)
                };
                SetTextColor(w_param as Handle, foreground);
                SetBkColor(w_param as Handle, background);
                Some(brush as LResult)
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                SetTextColor(w_param as Handle, COLOR_TEXT);
                SetBkColor(w_param as Handle, COLOR_PANEL_ALT);
                Some(BRUSH_PANEL_ALT as LResult)
            }
            _ => { let _ = hwnd; None }
        }
    }

    unsafe extern "system" fn page_window_proc(
        hwnd: Handle, message: u32, w_param: WParam, l_param: LParam,
    ) -> LResult {
        match message {
            WM_CTLCOLORSTATIC => {
                let id = GetDlgCtrlID(l_param as Handle);
                let (foreground, background, brush) = color_for(id);
                SetTextColor(w_param as Handle, foreground);
                SetBkColor(w_param as Handle, background);
                brush as LResult
            }
            WM_CTLCOLORBTN | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                apply_control_colors(hwnd, message, w_param, l_param).unwrap_or(0)
            }
            // Child controls notify their immediate parent (this page host),
            // not the top-level window. Forward commands to the main handler.
            WM_COMMAND => {
                let parent = GetParent(hwnd);
                if !parent.is_null() {
                    SendMessageW(parent, message, w_param, l_param)
                } else {
                    0
                }
            }
            _ => DefWindowProcW(hwnd, message, w_param, l_param),
        }
    }

    unsafe extern "system" fn window_proc(
        hwnd: Handle, message: u32, w_param: WParam, l_param: LParam,
    ) -> LResult {
        match message {
            WM_CTLCOLORSTATIC => {
                let id = GetDlgCtrlID(l_param as Handle);
                let (foreground, background, brush) = color_for(id);
                SetTextColor(w_param as Handle, foreground);
                SetBkColor(w_param as Handle, background);
                brush as LResult
            }
            WM_CTLCOLORBTN | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                apply_control_colors(hwnd, message, w_param, l_param).unwrap_or(0)
            }
            WM_COMMAND => {
                match (w_param & 0xffff) as i32 {
                    300 => show_page(0),
                    301 => show_page(1),
                    302 => show_page(2),
                    303 => show_page(3),
                    304 => show_page(4),
                    400 => open_log_folder(),
                    500 => save_flowseal_console_preference(),
                    505 => save_resource_saver_preference(),
                    506 => import_profile_from_path(),
                    511 => browse_profile_yaml(),
                    507 => show_selected_profile(),
                    501 => validate_selected_flowseal_script(),
                    502 => launch_selected_flowseal_script(),
                    503 => launch_flowseal_service_menu(),
                    _ => {}
                }
                0
            }
            WM_TIMER if w_param == FLOWSEAL_POLL_TIMER => {
                poll_flowseal_processes();
                0
            }
            WM_TIMER if w_param == TELEMETRY_TIMER => {
                update_live_telemetry();
                0
            }
            WM_DESTROY => {
                KillTimer(hwnd, FLOWSEAL_POLL_TIMER);
                KillTimer(hwnd, TELEMETRY_TIMER);
                shutdown_flowseal_processes();
                logging::info("ui", "main window closed");
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, message, w_param, l_param),
        }
    }

    fn read_engine_process_snapshot() -> Result<[Option<u32>; 3], String> {
        let processes = ksz_platform::windows_process::find_running_images(&[
            "winws2.exe",
            "goodbyedpi.exe", "goodbyedpi_x86.exe", "goodbyedpi_x64.exe", "byedpi.exe",
            "mihomo.exe", "mihomo-windows-amd64.exe",
        ]).map_err(|error| error.to_string())?;
        let mut found = [None, None, None];
        for process in processes {
            let filename = process.executable.file_name()
                .and_then(|name| name.to_str()).unwrap_or_default();
            if filename.eq_ignore_ascii_case("winws2.exe") {
                found[0] = Some(process.pid);
            } else if ["goodbyedpi.exe", "goodbyedpi_x86.exe", "goodbyedpi_x64.exe", "byedpi.exe"]
                .iter().any(|name| filename.eq_ignore_ascii_case(name)) {
                found[1] = Some(process.pid);
            } else if filename.eq_ignore_ascii_case("mihomo.exe")
                || filename.eq_ignore_ascii_case("mihomo-windows-amd64.exe") {
                found[2] = Some(process.pid);
            }
        }
        Ok(found)
    }

    fn cached_engine_process_snapshot() -> Result<[Option<u32>; 3], String> {
        let cache = ENGINE_PROCESS_SNAPSHOT.get_or_init(|| Mutex::new(None));
        let mut cache = cache.lock().map_err(|_| "process status cache is unavailable".to_string())?;
        if let Some((checked_at, result)) = cache.as_ref() {
            let cache_ttl = if RESOURCE_SAVER_ENABLED.load(Ordering::Relaxed) {
                std::time::Duration::from_secs(5)
            } else {
                std::time::Duration::from_secs(2)
            };
            if checked_at.elapsed() < cache_ttl {
                return result.clone();
            }
        }
        let result = read_engine_process_snapshot();
        *cache = Some((std::time::Instant::now(), result.clone()));
        result
    }

    unsafe fn set_engine_status_label(label: Handle, name: &str, pid: Option<u32>, error: bool) {
        if label.is_null() { return; }
        let text = if error {
            format!("○ {name} · проверка недоступна")
        } else if let Some(pid) = pid {
            format!("● {name} · PID {pid}")
        } else {
            format!("○ {name} · процесс не запущен")
        };
        let value = wide(&text);
        SetWindowTextW(label, value.as_ptr());
        InvalidateRect(label, null(), 1);
    }

    unsafe fn update_live_telemetry() {
        // Avoid polling and repainting hidden dashboard widgets on other pages.
        if CURRENT_PAGE != 0 { return; }
        let resource_saver = RESOURCE_SAVER_ENABLED.load(Ordering::Relaxed);
        if !resource_saver {
            ANIMATION_FRAME = ANIMATION_FRAME.wrapping_add(1);
        }
        match cached_engine_process_snapshot() {
            Ok(found) => {
                set_engine_status_label(FLOWSEAL_STATUS_LABEL, "FLOWSEAL", found[0], false);
                set_engine_status_label(DPI_STATUS_LABEL, "DPI", found[1], false);
                set_engine_status_label(MIHOMO_STATUS_LABEL, "MIHOMO VPN", found[2], false);
                if !ENGINE_STATUS_LABEL.is_null() {
                    let pulse = if resource_saver || ANIMATION_FRAME % 2 == 0 { "●" } else { "◉" };
                    let status = wide(&format!("{pulse}  ПРОЦЕССЫ ПРОВЕРЕНЫ · АКТИВНОСТЬ ТУННЕЛЯ НЕ ПОДТВЕРЖДЕНА"));
                    SetWindowTextW(ENGINE_STATUS_LABEL, status.as_ptr());
                    InvalidateRect(ENGINE_STATUS_LABEL, null(), 1);
                }
            }
            Err(error) => {
                set_engine_status_label(FLOWSEAL_STATUS_LABEL, "FLOWSEAL", None, true);
                set_engine_status_label(DPI_STATUS_LABEL, "DPI", None, true);
                set_engine_status_label(MIHOMO_STATUS_LABEL, "MIHOMO VPN", None, true);
                logging::debug("engines", &format!("process status inspection failed: {error}"));
                if !ENGINE_STATUS_LABEL.is_null() {
                    let status = wide("○  НЕ УДАЛОСЬ ПРОВЕРИТЬ СПИСОК ПРОЦЕССОВ");
                    SetWindowTextW(ENGINE_STATUS_LABEL, status.as_ptr());
                }
            }
        }
        let mut stats = MibIpStats::default();
        let mut rate = 0u64;
        if GetIpStatisticsEx(&mut stats, 2) == 0 {
            let total = u64::from(stats.in_receives) + u64::from(stats.out_requests);
            let previous = NETWORK_PREVIOUS.get_or_init(|| Mutex::new(None));
            if let Ok(mut previous) = previous.lock() {
                let now = std::time::Instant::now();
                if let Some((old_total, old_time)) = *previous {
                    let elapsed = now.duration_since(old_time).as_secs_f64();
                    if elapsed >= 0.5 {
                        rate = (total.wrapping_sub(old_total) as f64 / elapsed).round() as u64;
                    }
                }
                *previous = Some((total, now));
            }
        }
        let history = NETWORK_HISTORY.get_or_init(|| Mutex::new(Vec::with_capacity(48)));
        if let Ok(mut history) = history.lock() {
            history.push(rate);
            if history.len() > 48 { history.remove(0); }
            let max_value = history.iter().copied().max().unwrap_or(1).max(1);
            let bars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
            let mut graph = String::with_capacity(history.len() * 3);
            for value in history.iter() {
                let index = ((*value as u128 * 7) / max_value as u128).min(7) as usize;
                graph.push(bars[index]);
            }
            if !NETWORK_GRAPH_LABEL.is_null() {
                let value = wide(&graph);
                SetWindowTextW(NETWORK_GRAPH_LABEL, value.as_ptr());
            }
        }
        if !NETWORK_RATE_LABEL.is_null() {
            let value = wide(&format!("IPv4 · входящие + исходящие пакеты: {rate} пак./с"));
            SetWindowTextW(NETWORK_RATE_LABEL, value.as_ptr());
        }
    }

    unsafe fn show_page(page: usize) {
        CURRENT_PAGE = page;
        let headers = [
            ("Управление подключением", "DPI и VPN работают независимо — режим выбирается под задачу."),
            ("Профили Flowseal", "Проверка установок и безопасный запуск выбранных BAT-сценариев."),
            ("Подписки и импорт", "Раздел подготовки VPN-ссылок и управления подписками."),
            ("Диагностика системы", "Журнал событий KSZ и вывод запущенных сценариев Flowseal."),
            ("Настройки приложения", "Внешний вид, ресурсы и поведение KSZ Desktop."),
        ];
        if !MAIN_WINDOW.is_null() {
            if let Some((heading, subtitle)) = headers.get(page) {
                let heading_wide = wide(heading);
                let subtitle_wide = wide(subtitle);
                let heading_control = GetDlgItem(MAIN_WINDOW, 21);
                let subtitle_control = GetDlgItem(MAIN_WINDOW, 22);
                if !heading_control.is_null() { SetWindowTextW(heading_control, heading_wide.as_ptr()); }
                if !subtitle_control.is_null() { SetWindowTextW(subtitle_control, subtitle_wide.as_ptr()); }
            }
            for id in 300..=304 {
                let button = GetDlgItem(MAIN_WINDOW, id);
                if !button.is_null() { InvalidateRect(button, null(), 1); }
            }
        }
        let pages = [
            PAGE_OVERVIEW, PAGE_PROFILES, PAGE_SUBSCRIPTIONS,
            PAGE_DIAGNOSTICS, PAGE_SETTINGS,
        ];
        for (index, handle) in pages.into_iter().enumerate() {
            if !handle.is_null() {
                ShowWindow(handle, if index == page { SW_SHOW } else { SW_HIDE });
            }
        }
        if !DIAGNOSTICS_OPEN_BUTTON.is_null() {
            ShowWindow(DIAGNOSTICS_OPEN_BUTTON, if page == 3 { SW_SHOW } else { SW_HIDE });
        }
        if !FLOWSEAL_CONSOLE_CHECKBOX.is_null() {
            ShowWindow(FLOWSEAL_CONSOLE_CHECKBOX, if page == 4 { SW_SHOW } else { SW_HIDE });
        }
        if !PROFILE_COMBO.is_null() {
            ShowWindow(PROFILE_COMBO, if page == 1 { SW_SHOW } else { SW_HIDE });
        }
        if !PROFILE_STATUS_LABEL.is_null() {
            ShowWindow(PROFILE_STATUS_LABEL, if page == 1 { SW_SHOW } else { SW_HIDE });
        }
        if !PROFILE_IMPORT_PATH.is_null() {
            ShowWindow(PROFILE_IMPORT_PATH, if page == 2 { SW_SHOW } else { SW_HIDE });
        }
        if !PROFILE_BROWSE_BUTTON.is_null() {
            ShowWindow(PROFILE_BROWSE_BUTTON, if page == 2 { SW_SHOW } else { SW_HIDE });
        }
        if !FLOWSEAL_SCRIPT_COMBO.is_null() {
            ShowWindow(FLOWSEAL_SCRIPT_COMBO, if page == 1 { SW_SHOW } else { SW_HIDE });
        }
        if !FLOWSEAL_VALIDATE_BUTTON.is_null() {
            ShowWindow(FLOWSEAL_VALIDATE_BUTTON, if page == 1 { SW_SHOW } else { SW_HIDE });
        }
        if !FLOWSEAL_LAUNCH_BUTTON.is_null() {
            ShowWindow(FLOWSEAL_LAUNCH_BUTTON, if page == 1 { SW_SHOW } else { SW_HIDE });
        }
        if !FLOWSEAL_SERVICE_MENU_BUTTON.is_null() {
            ShowWindow(FLOWSEAL_SERVICE_MENU_BUTTON, if page == 1 { SW_SHOW } else { SW_HIDE });
        }
        logging::debug("ui", &format!("navigation page={page}"));
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn add_button(
        instance: Handle, parent: Handle, id: i32, value: &str,
        x: i32, y: i32, width: i32, height: i32, font: Handle,
    ) {
        let class = wide("BUTTON");
        let text = wide(value);
        let control = CreateWindowExW(
            0, class.as_ptr(), text.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON | BS_FLAT,
            x, y, width, height, parent, id as usize as Handle, instance, null_mut(),
        );
        if !control.is_null() {
            let empty = wide("");
            SetWindowTheme(control, empty.as_ptr(), empty.as_ptr());
            if !font.is_null() { SendMessageW(control, 0x0030, font as usize, 1); }
        }
    }

    unsafe fn create_page(instance: Handle, parent: Handle, id: i32, visible: bool) -> Handle {
        let class = wide("KSZDesktopPageHost");
        let title = wide("");
        CreateWindowExW(
            0, class.as_ptr(), title.as_ptr(),
            WS_CHILD | if visible { WS_VISIBLE } else { 0 },
            260, 155, 820, 620, parent, id as usize as Handle,
            instance, null_mut(),
        )
    }


    fn refresh_profile_items() -> String {
        let Some(store) = PROFILE_STORE.get() else {
            return "Хранилище профилей недоступно.".to_string();
        };
        match store.list() {
            Ok(items) => {
                let count = items.len();
                if let Some(cache) = PROFILE_ITEMS.get() {
                    if let Ok(mut cache) = cache.lock() { *cache = items; }
                } else {
                    let _ = PROFILE_ITEMS.set(Mutex::new(items));
                }
                format!("Хранилище готово · профилей: {count}")
            }
            Err(error) => format!("Не удалось прочитать профили: {error}"),
        }
    }

    unsafe fn populate_profile_combo() {
        if PROFILE_COMBO.is_null() { return; }
        SendMessageW(PROFILE_COMBO, CB_RESETCONTENT, 0, 0);
        let Some(items) = PROFILE_ITEMS.get() else { return; };
        let Ok(items) = items.lock() else { return; };
        for profile in items.iter() {
            let label = wide(&format!("{} · {} байт", profile.name, profile.config_bytes));
            SendMessageW(PROFILE_COMBO, CB_ADDSTRING, 0, label.as_ptr() as isize);
        }
        if !items.is_empty() { SendMessageW(PROFILE_COMBO, CB_SETCURSEL, 0, 0); }
    }

    unsafe fn show_selected_profile() {
        if PROFILE_COMBO.is_null() || PROFILE_STATUS_LABEL.is_null() { return; }
        let index = SendMessageW(PROFILE_COMBO, CB_GETCURSEL, 0, 0);
        let message = if index < 0 {
            "Нет выбранного профиля.".to_string()
        } else if let Some(items) = PROFILE_ITEMS.get() {
            match items.lock().ok().and_then(|items| items.get(index as usize).cloned()) {
                Some(profile) => format!("Выбран: {} · обновлён {} · {} байт. Только просмотр; запуск отключён.",
                    profile.name, profile.updated_unix_secs, profile.config_bytes),
                None => "Профиль не найден в локальном списке.".to_string(),
            }
        } else { "Список профилей недоступен.".to_string() };
        let value = wide(&message);
        SetWindowTextW(PROFILE_STATUS_LABEL, value.as_ptr());
    }

    unsafe fn browse_profile_yaml() {
        if PROFILE_IMPORT_PATH.is_null() { return; }
        let mut file_buffer = vec![0u16; 32768];
        let filter = wide("YAML files (*.yaml;*.yml)\\0*.yaml;*.yml\\0All files (*.*)\\0*.*\\0\\0");
        let title = wide("Выберите конфигурацию Mihomo");
        let mut dialog = OpenFileNameW {
            struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
            owner: MAIN_WINDOW,
            instance: null_mut(),
            filter: filter.as_ptr(),
            custom_filter: null_mut(),
            max_custom_filter: 0,
            filter_index: 1,
            file: file_buffer.as_mut_ptr(),
            max_file: file_buffer.len() as u32,
            file_title: null_mut(),
            max_file_title: 0,
            initial_dir: null(),
            title: title.as_ptr(),
            flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            file_offset: 0,
            file_extension: 0,
            default_extension: null(),
            custom_data: 0,
            hook: None,
            template_name: null(),
            reserved: null_mut(),
            reserved_value: 0,
            flags_ex: 0,
        };
        if GetOpenFileNameW(&mut dialog) != 0 {
            let end = file_buffer.iter().position(|unit| *unit == 0).unwrap_or(file_buffer.len());
            let path = String::from_utf16_lossy(&file_buffer[..end]);
            let value = wide(&path);
            SetWindowTextW(PROFILE_IMPORT_PATH, value.as_ptr());
            logging::info("profiles", "YAML file selected in file picker");
        }
    }

    unsafe fn import_profile_from_path() {
        if PROFILE_IMPORT_PATH.is_null() { return; }
        let length = GetWindowTextLengthW(PROFILE_IMPORT_PATH);
        if length <= 0 || length > 32768 {
            logging::info("profiles", "YAML import skipped: file path is empty or too long");
            return;
        }
        let mut path_buffer = vec![0u16; length as usize + 1];
        let copied = GetWindowTextW(PROFILE_IMPORT_PATH, path_buffer.as_mut_ptr(), path_buffer.len() as i32);
        if copied <= 0 { return; }
        let path = std::path::PathBuf::from(String::from_utf16_lossy(&path_buffer[..copied as usize]));
        let Some(store) = PROFILE_STORE.get() else { return; };
        let result = (|| -> std::io::Result<ksz_platform::profile_store::Profile> {
            let metadata = std::fs::metadata(&path)?;
            if !metadata.is_file() || metadata.len() == 0 || metadata.len() > 4 * 1024 * 1024 {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "YAML file must be 1 byte to 4 MiB"));
            }
            let file = std::fs::File::open(&path)?;
            let mut bytes = Vec::with_capacity(metadata.len() as usize);
            use std::io::Read;
            file.take(4 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
            let name = path.file_stem().and_then(|value| value.to_str()).unwrap_or("Mihomo profile");
            store.import(name, &bytes)
        })();
        match result {
            Ok(profile) => {
                let status = refresh_profile_items();
                populate_profile_combo();
                show_selected_profile();
                logging::info("profiles", &format!("YAML profile imported: id={} bytes={}", profile.id, profile.config_bytes));
                if !PROFILE_STATUS_LABEL.is_null() {
                    let message = wide(&format!("Импортирован «{}». {status}", profile.name));
                    SetWindowTextW(PROFILE_STATUS_LABEL, message.as_ptr());
                }
            }
            Err(error) => {
                logging::error("profiles", &format!("YAML import failed: {error}"));
                if !PROFILE_STATUS_LABEL.is_null() {
                    let message = wide(&format!("Импорт не выполнен: {error}"));
                    SetWindowTextW(PROFILE_STATUS_LABEL, message.as_ptr());
                }
            }
        }
    }

    unsafe fn save_resource_saver_preference() {
        if RESOURCE_SAVER_CHECKBOX.is_null() {
            return;
        }
        let enabled = SendMessageW(RESOURCE_SAVER_CHECKBOX, BM_GETCHECK, 0, 0) as usize
            == BST_CHECKED;
        RESOURCE_SAVER_ENABLED.store(enabled, Ordering::Relaxed);
        let Some(path) = RESOURCE_SAVER_PREF_PATH.get() else {
            logging::error("settings", "resource saver preference path is unavailable");
            return;
        };
        match std::fs::write(path, if enabled { "enabled" } else { "disabled" }) {
            Ok(()) => logging::info("settings", &format!("resource saver {}", if enabled { "enabled" } else { "disabled" })),
            Err(error) => logging::error("settings", &format!("cannot save resource saver preference: {error}")),
        }
        let poll_ms = if enabled { 1000 } else { 250 };
        let telemetry_ms = if enabled { 3000 } else { 1000 };
        if !MAIN_WINDOW.is_null() {
            KillTimer(MAIN_WINDOW, FLOWSEAL_POLL_TIMER);
            KillTimer(MAIN_WINDOW, TELEMETRY_TIMER);
            if SetTimer(MAIN_WINDOW, FLOWSEAL_POLL_TIMER, poll_ms, None) == 0 {
                logging::error("settings", "failed to update Flowseal polling timer");
            }
            if SetTimer(MAIN_WINDOW, TELEMETRY_TIMER, telemetry_ms, None) == 0 {
                logging::error("settings", "failed to update telemetry timer");
            }
        }
    }

    unsafe fn save_flowseal_console_preference() {
        if FLOWSEAL_CONSOLE_CHECKBOX.is_null() {
            return;
        }
        let checked = SendMessageW(FLOWSEAL_CONSOLE_CHECKBOX, BM_GETCHECK, 0, 0) as usize
            == BST_CHECKED;
        let Some(path) = FLOWSEAL_CONSOLE_PREF_PATH.get() else {
            logging::error("flowseal", "console preference path is unavailable");
            return;
        };
        let value = if checked { "separate" } else { "embedded" };
        match std::fs::write(path, value) {
            Ok(()) => logging::info("flowseal", &format!("BAT console preference saved: {value}")),
            Err(error) => logging::error("flowseal", &format!("cannot save BAT console preference: {error}")),
        }
    }

    unsafe fn validate_selected_flowseal_script() {
        if FLOWSEAL_SCRIPT_COMBO.is_null() {
            logging::error("flowseal", "script selector is unavailable");
            return;
        }
        let selected = SendMessageW(FLOWSEAL_SCRIPT_COMBO, CB_GETCURSEL, 0, 0);
        let choices = FLOWSEAL_SCRIPT_CHOICES.get_or_init(|| Mutex::new(Vec::new()));
        let Ok(choices) = choices.lock() else {
            logging::error("flowseal", "BAT scenario list is unavailable");
            return;
        };
        if selected < 0 || selected as usize >= choices.len() {
            logging::error("flowseal", "no BAT scenario selected");
            return;
        }
        let (installation, script) = &choices[selected as usize];
        match ksz_platform::FlowsealProbe::resolve_batch_script(installation, script) {
            Ok(path) => logging::info("flowseal", &format!("selected BAT validated; root={} script={}", installation.root.display(), path.display())),
            Err(error) => logging::error("flowseal", &format!("selected BAT validation failed; script={}: {error}", script.relative_path.display())),
        }
    }

    unsafe fn launch_flowseal_service_menu() {
        let target = FLOWSEAL_SERVICE_MENU_TARGET.get_or_init(|| Mutex::new(None));
        let Ok(target) = target.lock() else {
            logging::error("flowseal", "service.bat target state is unavailable");
            return;
        };
        let Some((root, service_script)) = target.as_ref() else {
            logging::error("flowseal", "service.bat was not found in the detected Flowseal installation");
            return;
        };
        let normalize = |value: &std::path::Path| -> std::path::PathBuf {
            let text = value.to_string_lossy();
            if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
                std::path::PathBuf::from(format!(r"\\{}", rest))
            } else if let Some(rest) = text.strip_prefix(r"\\?\") {
                std::path::PathBuf::from(rest)
            } else {
                value.to_path_buf()
            }
        };
        let root = normalize(root);
        let service_script = normalize(service_script);
        if !service_script.starts_with(&root) || !service_script.is_file() {
            logging::error("flowseal", "service.bat launch rejected: script is missing or outside the Flowseal root");
            return;
        }
        let script_text = service_script.to_string_lossy();
        if script_text.chars().any(|character| {
            matches!(character, '%' | '!' | '^' | '&' | '|' | '<' | '>' | '"' | '\r' | '\n')
        }) {
            logging::error("flowseal", "service.bat launch rejected: path contains cmd.exe metacharacters");
            return;
        }
        let command_processor = std::env::var_os("COMSPEC")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("SystemRoot").map(|value| std::path::PathBuf::from(value).join("System32").join("cmd.exe")));
        let Some(command_processor) = command_processor else {
            logging::error("flowseal", "cannot locate Windows command processor");
            return;
        };
        let operation = wide("runas");
        let executable = wide(command_processor.to_string_lossy().as_ref());
        let parameters = wide(&format!("/D /S /C \"\"{}\"\"", script_text));
        let directory = wide(root.to_string_lossy().as_ref());
        let result = ShellExecuteW(null_mut(), operation.as_ptr(), executable.as_ptr(),
            parameters.as_ptr(), directory.as_ptr(), SW_SHOW);
        let code = result as isize;
        if code <= 32 {
            logging::error("flowseal", &format!("service.bat elevated launch failed; ShellExecute code={code} (UAC may have been cancelled)"));
        } else {
            logging::info("flowseal", &format!("opened Flowseal service.bat management menu with UAC; script={} working_directory={}", service_script.display(), root.display()));
        }
    }

    unsafe fn launch_selected_flowseal_script() {
        let Some(combo) = (!FLOWSEAL_SCRIPT_COMBO.is_null()).then_some(FLOWSEAL_SCRIPT_COMBO) else {
            logging::error("flowseal", "script selector is unavailable");
            return;
        };
        let selected = SendMessageW(combo, CB_GETCURSEL, 0, 0);
        let choices = FLOWSEAL_SCRIPT_CHOICES.get_or_init(|| Mutex::new(Vec::new()));
        let Ok(choices) = choices.lock() else {
            logging::error("flowseal", "BAT scenario list is unavailable");
            return;
        };
        if selected < 0 || selected as usize >= choices.len() {
            logging::error("flowseal", "launch rejected: no BAT scenario selected");
            return;
        }
        let (installation, script) = &choices[selected as usize];
        let path = match ksz_platform::FlowsealProbe::resolve_batch_script(installation, script) {
            Ok(path) => path,
            Err(error) => {
                logging::error("flowseal", &format!("launch rejected by BAT path validation: {error}"));
                return;
            }
        };
        // FlowsealProbe canonicalizes paths on Windows, which can produce the
        // extended-length \\\\?\\ prefix. cmd.exe does not accept that prefix
        // in a batch-file command, so convert it to a normal Win32 path first.
        let cmd_compatible_path = |value: &std::path::Path| -> std::path::PathBuf {
            let text = value.to_string_lossy();
            if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
                std::path::PathBuf::from(format!(r"\\{}", rest))
            } else if let Some(rest) = text.strip_prefix(r"\\?\") {
                std::path::PathBuf::from(rest)
            } else {
                value.to_path_buf()
            }
        };
        let path = cmd_compatible_path(&path);
        let working_directory = cmd_compatible_path(
            path.parent().unwrap_or(&installation.root)
        );
        let is_service_menu = path.file_name().and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("service.bat"));
        drop(choices);
        if is_service_menu {
            logging::info("flowseal", "service.bat selected; routing to the elevated interactive management menu");
            launch_flowseal_service_menu();
            return;
        }

        let separate = !FLOWSEAL_CONSOLE_CHECKBOX.is_null()
            && SendMessageW(FLOWSEAL_CONSOLE_CHECKBOX, BM_GETCHECK, 0, 0) as usize == BST_CHECKED;
        let command_processor = std::env::var_os("COMSPEC")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("SystemRoot").map(|root| std::path::PathBuf::from(root).join("System32").join("cmd.exe")));
        let Some(command_processor) = command_processor else {
            logging::error("flowseal", "cannot locate Windows command processor");
            return;
        };
        // cmd.exe expands several characters even inside quoted paths. Reject them
        // rather than allowing a discovered BAT path to alter the command being run.
        let path_text = path.to_string_lossy();
        if path_text.chars().any(|character| {
            matches!(character, '%' | '!' | '^' | '&' | '|' | '<' | '>' | '"' | '\r' | '\n')
        }) {
            logging::error("flowseal", "launch rejected: BAT path contains cmd.exe metacharacters");
            return;
        }
        // Invoke the BAT through CALL so cmd.exe returns its exit status reliably
        // and paths containing spaces remain a single quoted argument.
        let command_line = format!("call \"{}\"", path_text);
        let elevated = IsUserAnAdmin() != 0;
        logging::info("flowseal", &format!(
            "additional BAT launch requested; script={} working_directory={} elevated={} console={}",
            path.display(), working_directory.display(), elevated,
            if separate { "separate" } else { "embedded" }
        ));
        let spec = ProcessSpec::new(command_processor)
            .args(["/D", "/S", "/C"])
            .arg(command_line)
            .working_directory(working_directory);

        if separate {
            let state = FLOWSEAL_CONSOLE_PROCESS.get_or_init(|| Mutex::new(None));
            let Ok(mut state) = state.lock() else {
                logging::error("flowseal", "console process state is unavailable");
                return;
            };
            if state.is_some() {
                logging::error("flowseal", "launch rejected: previous Flowseal console process is still running");
                return;
            }
            match spec.spawn_console() {
                Ok(mut process) => {
                    let pid = process.id();
                    match process.assign_to_job() {
                        Ok(job) => {
                            match FLOWSEAL_PROCESS_JOBS.get_or_init(|| Mutex::new(Vec::new())).lock() {
                                Ok(mut jobs) => jobs.push((pid, job)),
                                Err(_) => {
                                    // Dropping this private Job Object kills the assigned process tree.
                                    logging::error("flowseal", "cannot retain process Job Object; aborting launch and closing the Job Object");
                                    drop(job);
                                    return;
                                }
                            }
                        }
                        Err(error) => {
                            logging::error("flowseal", &format!(
                                "cannot contain BAT process tree in Windows Job Object; aborting launch; error={error}"
                            ));
                            match process.terminate(std::time::Duration::ZERO) {
                                Ok(status) => logging::info("flowseal", &format!(
                                    "uncontained BAT direct child terminated after Job Object assignment failure; success={} code={:?}",
                                    status.success(), status.code()
                                )),
                                Err(stop_error) => logging::error("flowseal", &format!(
                                    "failed to terminate BAT child after Job Object assignment failure: {stop_error}"
                                )),
                            }
                            return;
                        },
                    }
                    logging::info("flowseal", &format!("BAT launched in separate console; pid={pid}"));
                    *state = Some(process);
                }
                Err(error) => logging::error("flowseal", &format!("separate-console BAT launch failed: {error}")),
            }
        } else {
            let state = FLOWSEAL_EMBEDDED_PROCESS.get_or_init(|| Mutex::new(None));
            let Ok(mut state) = state.lock() else {
                logging::error("flowseal", "embedded process state is unavailable");
                return;
            };
            if state.is_some() {
                logging::error("flowseal", "launch rejected: previous embedded Flowseal process is still running");
                return;
            }
            match spec.spawn_with_output() {
                Ok(mut process) => {
                    let pid = process.id();
                    match process.assign_to_job() {
                        Ok(job) => {
                            match FLOWSEAL_PROCESS_JOBS.get_or_init(|| Mutex::new(Vec::new())).lock() {
                                Ok(mut jobs) => jobs.push((pid, job)),
                                Err(_) => {
                                    logging::error("flowseal", "cannot retain process Job Object; aborting launch and closing the Job Object");
                                    drop(job);
                                    return;
                                }
                            }
                        }
                        Err(error) => {
                            logging::error("flowseal", &format!(
                                "cannot contain BAT process tree in Windows Job Object; aborting launch; error={error}"
                            ));
                            match process.terminate(std::time::Duration::ZERO) {
                                Ok(status) => logging::info("flowseal", &format!(
                                    "uncontained BAT direct child terminated after Job Object assignment failure; success={} code={:?}",
                                    status.success(), status.code()
                                )),
                                Err(stop_error) => logging::error("flowseal", &format!(
                                    "failed to terminate BAT child after Job Object assignment failure: {stop_error}"
                                )),
                            }
                            return;
                        },
                    }
                    logging::info("flowseal", &format!("BAT launched with embedded output capture; pid={pid}"));
                    *state = Some(process);
                }
                Err(error) => logging::error("flowseal", &format!("embedded BAT launch failed: {error}")),
            }
        }
    }

    fn release_flowseal_job(pid: u32) {
        let jobs = FLOWSEAL_PROCESS_JOBS.get_or_init(|| Mutex::new(Vec::new()));
        if let Ok(mut jobs) = jobs.lock() {
            if let Some(index) = jobs.iter().position(|(owned_pid, _)| *owned_pid == pid) {
                // Dropping the private Job Object closes its handle. The process
                // has exited (or its state became unverifiable), so this also
                // guarantees any remaining descendants are terminated.
                jobs.remove(index);
                logging::debug("flowseal", &format!("released process Job Object; pid={pid}"));
            }
        }
    }

    fn shutdown_flowseal_processes() {
        // Closing the private Job Objects terminates only process trees launched
        // by this KSZ instance. The elevated service.bat menu is intentionally
        // outside this ownership boundary and is never stopped here.
        let jobs = FLOWSEAL_PROCESS_JOBS.get_or_init(|| Mutex::new(Vec::new()));
        if let Ok(mut jobs) = jobs.lock() {
            let count = jobs.len();
            jobs.clear();
            if count > 0 {
                logging::info("flowseal", &format!("closed {count} owned process Job Object(s); Flowseal BAT process trees stopped"));
            }
        }

        let embedded = FLOWSEAL_EMBEDDED_PROCESS.get_or_init(|| Mutex::new(None));
        if let Ok(mut state) = embedded.lock() {
            if let Some(mut process) = state.take() {
                match process.terminate(std::time::Duration::from_millis(300)) {
                    Ok(status) => logging::info("flowseal", &format!(
                        "embedded BAT direct child stopped during app shutdown; success={} code={:?}",
                        status.success(), status.code()
                    )),
                    Err(error) => logging::error("flowseal", &format!(
                        "failed to stop embedded BAT direct child during app shutdown: {error}"
                    )),
                }
            }
        }

        let console = FLOWSEAL_CONSOLE_PROCESS.get_or_init(|| Mutex::new(None));
        if let Ok(mut state) = console.lock() {
            if let Some(mut process) = state.take() {
                match process.terminate(std::time::Duration::from_millis(300)) {
                    Ok(status) => logging::info("flowseal", &format!(
                        "separate-console BAT direct child stopped during app shutdown; success={} code={:?}",
                        status.success(), status.code()
                    )),
                    Err(error) => logging::error("flowseal", &format!(
                        "failed to stop separate-console BAT direct child during app shutdown: {error}"
                    )),
                }
            }
        }
    }

    fn decode_flowseal_output(bytes: &[u8]) -> String {
        if let Ok(utf8) = std::str::from_utf8(bytes) {
            return utf8.to_string();
        }
        if bytes.is_empty() {
            return String::new();
        }

        // Flowseal batch files commonly write using the active OEM console
        // code page (e.g. CP866). Decode that before falling back to ACP/UTF-8
        // replacement so diagnostics remain readable on non-English Windows.
        for code_page in [CP_OEMCP, CP_ACP] {
            let required = unsafe {
                MultiByteToWideChar(
                    code_page,
                    0,
                    bytes.as_ptr(),
                    bytes.len().min(i32::MAX as usize) as i32,
                    null_mut(),
                    0,
                )
            };
            if required <= 0 {
                continue;
            }
            let mut wide = vec![0u16; required as usize];
            let written = unsafe {
                MultiByteToWideChar(
                    code_page,
                    0,
                    bytes.as_ptr(),
                    bytes.len().min(i32::MAX as usize) as i32,
                    wide.as_mut_ptr(),
                    required,
                )
            };
            if written > 0 {
                wide.truncate(written as usize);
                return String::from_utf16_lossy(&wide);
            }
        }
        String::from_utf8_lossy(bytes).into_owned()
    }

    fn emit_flowseal_line(stream: ProcessOutputStream, bytes: &[u8]) {
        let line = decode_flowseal_output(bytes);
        let normalized = line.trim();
        if normalized.is_empty() { return; }
        let sensitive = logging::is_sensitive_output(normalized);
        let rendered = if sensitive { "[sensitive output line redacted]" } else { normalized };
        match stream {
            ProcessOutputStream::Stderr => {
                // Never persist raw process-output bytes: hex encoding would bypass
                // textual secret redaction for credentials in unfamiliar formats.
                logging::error("flowseal.stderr", &format!("{rendered} [bytes={}]", bytes.len()));
            }
            ProcessOutputStream::Stdout => logging::info("flowseal.stdout", rendered),
        }
        unsafe {
            if !FLOWSEAL_LOG_VIEW.is_null() {
                let mut visible = rendered.to_string();
                visible.push_str("\r\n");
                let wide_text: Vec<u16> = visible.encode_utf16().chain(std::iter::once(0)).collect();
                SendMessageW(FLOWSEAL_LOG_VIEW, EM_SETSEL, usize::MAX, usize::MAX as isize);
                SendMessageW(FLOWSEAL_LOG_VIEW, EM_REPLACESEL, 0, wide_text.as_ptr() as isize);
            }
        }
    }

    fn buffer_flowseal_output(stream: ProcessOutputStream, bytes: &[u8], flush: bool) {
        let buffers = FLOWSEAL_OUTPUT_BUFFERS.get_or_init(|| Mutex::new((Vec::new(), Vec::new())));
        let Ok(mut buffers) = buffers.lock() else { return; };
        let buffer = match stream {
            ProcessOutputStream::Stdout => &mut buffers.0,
            ProcessOutputStream::Stderr => &mut buffers.1,
        };
        buffer.extend_from_slice(bytes);
        let mut start = 0usize;
        while let Some(relative_end) = buffer[start..].iter().position(|byte| *byte == b'\n') {
            let end = start + relative_end;
            let line_end = if end > start && buffer[end - 1] == b'\r' { end - 1 } else { end };
            emit_flowseal_line(stream, &buffer[start..line_end]);
            start = end + 1;
        }
        if start > 0 { buffer.drain(..start); }
        if buffer.len() > 64 * 1024 {
            emit_flowseal_line(stream, b"[output line exceeded 64 KiB; truncated]");
            buffer.clear();
        }
        if flush && !buffer.is_empty() {
            emit_flowseal_line(stream, buffer);
            buffer.clear();
        }
    }

    fn poll_flowseal_processes() {
        let embedded = FLOWSEAL_EMBEDDED_PROCESS.get_or_init(|| Mutex::new(None));
        if let Ok(mut state) = embedded.lock() {
            if let Some(process) = state.as_mut() {
                // Bound work per UI tick: a noisy BAT script must not monopolize
                // the window thread by continuously refilling the output channel.
                let mut drained_chunks = 0usize;
                while drained_chunks < 64 {
                    match process.try_recv_output() {
                        Ok(chunk) => {
                            drained_chunks += 1;
                            buffer_flowseal_output(chunk.stream, &chunk.bytes, false);
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            match process.try_wait() {
                                Ok(Some(status)) => {
                                    buffer_flowseal_output(ProcessOutputStream::Stdout, &[], true);
                                    buffer_flowseal_output(ProcessOutputStream::Stderr, &[], true);
                                    let pid = process.id();
                                    logging::info("flowseal", &format!("embedded BAT process exited; pid={pid} success={} code={:?}", status.success(), status.code()));
                                    release_flowseal_job(pid);
                                    *state = None;
                                }
                                Ok(None) => {}
                                Err(error) => {
                                    let pid = process.id();
                                    logging::error("flowseal", &format!("cannot query embedded BAT process; pid={pid}: {error}"));
                                    release_flowseal_job(pid);
                                    *state = None;
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }

        let console = FLOWSEAL_CONSOLE_PROCESS.get_or_init(|| Mutex::new(None));
        if let Ok(mut state) = console.lock() {
            if let Some(process) = state.as_mut() {
                match process.try_wait() {
                    Ok(Some(status)) => {
                        let pid = process.id();
                        logging::info("flowseal", &format!("separate-console BAT process exited; pid={pid} success={} code={:?}", status.success(), status.code()));
                        release_flowseal_job(pid);
                        *state = None;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        let pid = process.id();
                        logging::error("flowseal", &format!("cannot query separate-console BAT process; pid={pid}: {error}"));
                        release_flowseal_job(pid);
                        *state = None;
                    }
                }
            }
        }
    }

    unsafe fn open_log_folder() {
        let operation = wide("open");
        let directory = std::ptr::addr_of!(LOG_DIR_PTR).read();
        if directory.is_null() {
            logging::error("ui", "log directory path is unavailable");
            return;
        }
        let result = ShellExecuteW(null_mut(), operation.as_ptr(), directory,
            null(), null(), SW_SHOW);
        if (result as usize) <= 32 {
            logging::error("ui", "failed to open diagnostics folder");
        } else {
            logging::info("ui", "opened diagnostics folder");
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn add_text(
        instance: Handle, parent: Handle, id: i32, value: &str,
        x: i32, y: i32, width: i32, height: i32, font: Handle, centered: bool,
    ) {
        let class = wide("STATIC");
        let text = wide(value);
        let style = WS_CHILD | WS_VISIBLE | if centered { SS_CENTER } else { SS_LEFT };
        let control = CreateWindowExW(
            0, class.as_ptr(), text.as_ptr(), style, x, y, width, height,
            parent, id as usize as Handle, instance, null_mut(),
        );
        if !control.is_null() && !font.is_null() {
            SendMessageW(control, 0x0030, font as usize, 1);
        }
    }

    pub fn run(log_path: &std::path::Path) -> Result<(), String> {
        logging::info("ui", "creating dashboard window");
        unsafe {
            let instance = GetModuleHandleW(null());
            if instance.is_null() {
                return Err("Не удалось получить дескриптор приложения".into());
            }

            BRUSH_BG = CreateSolidBrush(COLOR_BG);
            BRUSH_SIDEBAR = CreateSolidBrush(COLOR_SIDEBAR);
            BRUSH_PANEL = CreateSolidBrush(COLOR_PANEL);
            BRUSH_PANEL_ALT = CreateSolidBrush(COLOR_PANEL_ALT);
            let face = wide("Segoe UI");
            FONT_TITLE = CreateFontW(31, 0, 0, 0, FW_BOLD, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            FONT_HEADING = CreateFontW(18, 0, 0, 0, FW_SEMIBOLD, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            FONT_BODY = CreateFontW(15, 0, 0, 0, FW_NORMAL, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            FONT_SMALL = CreateFontW(12, 0, 0, 0, FW_NORMAL, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());

            let class_name = wide("KSZDesktopMainWindow");
            let window_title = wide("KSZ Desktop");
            let class = WindowClassW {
                style: 0, wnd_proc: Some(window_proc), class_extra: 0, window_extra: 0,
                instance, icon: null_mut(), cursor: null_mut(), background: BRUSH_BG,
                menu_name: null(), class_name: class_name.as_ptr(),
            };
            if RegisterClassW(&class) == 0 {
                return Err("Не удалось зарегистрировать класс окна".into());
            }

            // Page hosts handle WM_CTLCOLORSTATIC themselves; otherwise Windows
            // paints child STATIC controls with the system's default white brush.
            let page_class_name = wide("KSZDesktopPageHost");
            let page_class = WindowClassW {
                style: 0, wnd_proc: Some(page_window_proc), class_extra: 0, window_extra: 0,
                instance, icon: null_mut(), cursor: null_mut(), background: BRUSH_PANEL,
                menu_name: null(), class_name: page_class_name.as_ptr(),
            };
            if RegisterClassW(&page_class) == 0 {
                return Err("Не удалось зарегистрировать класс страниц".into());
            }

            let hwnd = CreateWindowExW(
                0, class_name.as_ptr(), window_title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT, CW_USEDEFAULT, 1120, 850,
                null_mut(), null_mut(), instance, null_mut(),
            );
            if hwnd.is_null() {
                return Err("Не удалось создать окно KSZ Desktop".into());
            }

            MAIN_WINDOW = hwnd;

            // Persistent navigation rail.
            add_text(instance, hwnd, 1, "K  K S Z", 26, 28, 205, 48, FONT_TITLE, false);
            add_text(instance, hwnd, 2, "DESKTOP CONTROL", 29, 77, 190, 24, FONT_SMALL, false);
            add_button(instance, hwnd, 300, "Обзор", 22, 145, 205, 38, FONT_BODY);
            add_button(instance, hwnd, 301, "Профили", 22, 193, 205, 38, FONT_BODY);
            add_button(instance, hwnd, 302, "Подписки", 22, 241, 205, 38, FONT_BODY);
            add_button(instance, hwnd, 303, "Диагностика", 22, 289, 205, 38, FONT_BODY);
            add_button(instance, hwnd, 304, "Настройки", 22, 337, 205, 38, FONT_BODY);
            add_text(instance, hwnd, 8, "СИСТЕМА", 30, 610, 190, 22, FONT_SMALL, false);
            add_text(instance, hwnd, 9, "Windows 10 / 11 · x64", 30, 640, 190, 26, FONT_SMALL, false);

            // Shared page header.
            add_text(instance, hwnd, 20, "KSZ DESKTOP  /  CONTROL CENTER", 270, 34, 650, 28, FONT_SMALL, false);
            add_text(instance, hwnd, 21, "Управление подключением", 270, 65, 690, 48, FONT_TITLE, false);
            add_text(instance, hwnd, 22, "DPI и VPN работают независимо — режим выбирается под задачу.", 272, 119, 760, 28, FONT_BODY, false);

            // Each section is a separate page; only the selected page is visible.
            PAGE_OVERVIEW = create_page(instance, hwnd, 110, true);
            PAGE_PROFILES = create_page(instance, hwnd, 111, false);
            PAGE_SUBSCRIPTIONS = create_page(instance, hwnd, 112, false);
            PAGE_DIAGNOSTICS = create_page(instance, hwnd, 113, false);
            PAGE_SETTINGS = create_page(instance, hwnd, 114, false);

            // Overview page.
            add_text(instance, PAGE_OVERVIEW, 120, "ОБЗОР СИСТЕМЫ", 20, 18, 600, 34, FONT_HEADING, false);
            add_text(instance, PAGE_OVERVIEW, 121, "РЕЖИМЫ РАБОТЫ", 20, 66, 400, 28, FONT_SMALL, false);
            add_text(instance, PAGE_OVERVIEW, 122, "DPI ONLY\nFlowseal DPI\nТолько обход DPI", 20, 105, 240, 112, FONT_BODY, false);
            add_text(instance, PAGE_OVERVIEW, 123, "DPI + VPN\nFlowseal + Mihomo\nСовместная работа двух движков", 280, 105, 240, 112, FONT_BODY, false);
            add_text(instance, PAGE_OVERVIEW, 124, "VPN ONLY\nMihomo VPN\nБез запуска Flowseal", 540, 105, 240, 112, FONT_BODY, false);
            add_text(instance, PAGE_OVERVIEW, 125, "СОСТОЯНИЕ ДВИЖКОВ", 20, 250, 430, 30, FONT_HEADING, false);
            add_text(instance, PAGE_OVERVIEW, 126, "FLOWSEAL DPI\nПроверяется процесс winws2.exe\nЗапущенный процесс не гарантирует фильтрацию трафика.", 20, 294, 360, 112, FONT_BODY, false);
            add_text(instance, PAGE_OVERVIEW, 127, "MIHOMO VPN\nПроверяется процесс mihomo.exe\nНаличие процесса не подтверждает активный туннель.", 400, 294, 360, 112, FONT_BODY, false);
            FLOWSEAL_STATUS_LABEL = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("○ FLOWSEAL · проверка...").as_ptr(), WS_CHILD | WS_VISIBLE | SS_LEFT, 20, 410, 245, 26, PAGE_OVERVIEW, 45usize as Handle, instance, null_mut());
            DPI_STATUS_LABEL = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("○ DPI · проверка...").as_ptr(), WS_CHILD | WS_VISIBLE | SS_LEFT, 280, 410, 245, 26, PAGE_OVERVIEW, 46usize as Handle, instance, null_mut());
            MIHOMO_STATUS_LABEL = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("○ MIHOMO VPN · проверка...").as_ptr(), WS_CHILD | WS_VISIBLE | SS_LEFT, 540, 410, 245, 26, PAGE_OVERVIEW, 47usize as Handle, instance, null_mut());
            for label in [FLOWSEAL_STATUS_LABEL, DPI_STATUS_LABEL, MIHOMO_STATUS_LABEL] {
                if !label.is_null() { SendMessageW(label, 0x0030, FONT_SMALL as usize, 1); }
            }
            ENGINE_STATUS_LABEL = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("●  ПРОЦЕССЫ ПРОВЕРЕНЫ · АКТИВНОСТЬ ТУННЕЛЯ НЕ ПОДТВЕРЖДЕНА").as_ptr(), WS_CHILD | WS_VISIBLE | SS_LEFT, 20, 448, 760, 30, PAGE_OVERVIEW, 42usize as Handle, instance, null_mut());
            if !ENGINE_STATUS_LABEL.is_null() { SendMessageW(ENGINE_STATUS_LABEL, 0x0030, FONT_BODY as usize, 1); }
            add_text(instance, PAGE_OVERVIEW, 170, "СЕТЕВАЯ АКТИВНОСТЬ · IPv4", 20, 492, 500, 26, FONT_SMALL, false);
            NETWORK_GRAPH_LABEL = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("Ожидание данных…").as_ptr(), WS_CHILD | WS_VISIBLE | SS_LEFT, 20, 526, 760, 54, PAGE_OVERVIEW, 43usize as Handle, instance, null_mut());
            if !NETWORK_GRAPH_LABEL.is_null() { SendMessageW(NETWORK_GRAPH_LABEL, 0x0030, FONT_HEADING as usize, 1); }
            NETWORK_RATE_LABEL = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("IPv4 · входящие + исходящие пакеты: ожидание").as_ptr(), WS_CHILD | WS_VISIBLE | SS_LEFT, 20, 584, 760, 28, PAGE_OVERVIEW, 44usize as Handle, instance, null_mut());
            if !NETWORK_RATE_LABEL.is_null() { SendMessageW(NETWORK_RATE_LABEL, 0x0030, FONT_SMALL as usize, 1); }
            add_text(instance, PAGE_OVERVIEW, 128, "График показывает системную IPv4-активность. Статус процесса не является проверкой доступности сайтов или VPN-туннеля.", 20, 626, 760, 48, FONT_SMALL, false);

            // Profiles page.
            add_text(instance, PAGE_PROFILES, 130, "ПРОФИЛИ", 20, 18, 600, 34, FONT_HEADING, false);
            add_text(instance, PAGE_PROFILES, 131, "Локальное хранилище конфигураций Mihomo. Проверка YAML и запуск ядра будут отдельными этапами.", 20, 72, 740, 48, FONT_BODY, false);
            add_text(instance, PAGE_PROFILES, 132, "СОХРАНЁННЫЕ ПРОФИЛИ", 20, 140, 400, 28, FONT_SMALL, false);
            let profile_base = std::env::var_os("LOCALAPPDATA")
                .or_else(|| std::env::var_os("APPDATA"))
                .map(std::path::PathBuf::from)
                .or_else(|| std::env::current_exe().ok().and_then(|path| path.parent().map(std::path::Path::to_path_buf)));
            let profile_root = profile_base
                .unwrap_or_else(|| std::path::PathBuf::from("."))
                .join("KSZ-Desktop")
                .join("profiles");
            let profile_store_status = match ksz_platform::profile_store::ProfileStore::open(&profile_root) {
                Ok(store) => {
                    let _ = PROFILE_STORE.set(store);
                    refresh_profile_items()
                }
                Err(error) => format!("Не удалось открыть хранилище профилей: {error}"),
            };
            add_text(instance, PAGE_PROFILES, 133, &profile_store_status, 20, 182, 740, 58, FONT_BODY, false);
            add_text(instance, PAGE_PROFILES, 134, "ВЫБРАННЫЙ ПРОФИЛЬ", 20, 248, 400, 24, FONT_SMALL, false);
            PROFILE_COMBO = CreateWindowExW(0, wide("COMBOBOX").as_ptr(), wide("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST, 20, 278, 480, 180, PAGE_PROFILES, 507usize as Handle, instance, null_mut());
            if !PROFILE_COMBO.is_null() {
                let empty = wide("");
                SetWindowTheme(PROFILE_COMBO, empty.as_ptr(), empty.as_ptr());
                SendMessageW(PROFILE_COMBO, 0x0030, FONT_BODY as usize, 1);
                populate_profile_combo();
                show_selected_profile();
            }
            PROFILE_STATUS_LABEL = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("Выбор профиля не запускает и не применяет конфигурацию.").as_ptr(), WS_CHILD | WS_VISIBLE | SS_LEFT, 20, 330, 740, 52, PAGE_PROFILES, 509usize as Handle, instance, null_mut());
            if !PROFILE_STATUS_LABEL.is_null() { SendMessageW(PROFILE_STATUS_LABEL, 0x0030, FONT_SMALL as usize, 1); }
            add_text(instance, PAGE_PROFILES, 510, "Импорт YAML — на вкладке «Подписки и импорт». DPI и Flowseal не затрагиваются.", 20, 390, 740, 38, FONT_SMALL, false);

            // Read-only discovery of common Flowseal installation locations.
            // No BAT file is executed and no user strategy file is modified.
            let mut flowseal_roots = Vec::new();
            if let Ok(executable) = std::env::current_exe() {
                if let Some(parent) = executable.parent() {
                    flowseal_roots.push(parent.to_path_buf());
                    flowseal_roots.push(parent.join("Flowseal"));
                    // Portable layout used by this installation: <app>/data/Flowseal.
                    flowseal_roots.push(parent.join("data").join("Flowseal"));
                }
            }
            if let Some(program_files) = std::env::var_os("ProgramFiles") {
                flowseal_roots.push(std::path::PathBuf::from(program_files).join("Flowseal"));
            }
            if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
                flowseal_roots.push(std::path::PathBuf::from(local_app_data).join("Flowseal"));
            }
            flowseal_roots.sort();
            flowseal_roots.dedup();
            let mut script_choices = Vec::new();
            let mut service_menu_target: Option<(std::path::PathBuf, std::path::PathBuf)> = None;
            let flowseal_installations = ksz_platform::FlowsealProbe::discover(flowseal_roots);
            let flowseal_status = match flowseal_installations {
                Ok(installations) if installations.is_empty() => "Flowseal не найден в стандартных папках. BAT-файлы не запускались.".to_string(),
                Ok(installations) => {
                    let mut lines = vec![format!("Найдено установок Flowseal: {}", installations.len())];
                    for installation in installations.iter().take(3) {
                        if service_menu_target.is_none() {
                            if let Some(service) = installation.batch_scripts.iter().find(|script| {
                                script.relative_path.file_name().and_then(|name| name.to_str())
                                    .is_some_and(|name| name.eq_ignore_ascii_case("service.bat"))
                            }) {
                                match ksz_platform::FlowsealProbe::resolve_batch_script(installation, service) {
                                    Ok(path) => service_menu_target = Some((installation.root.clone(), path)),
                                    Err(error) => logging::error("flowseal", &format!("service.bat discovery validation failed: {error}")),
                                }
                            }
                        }
                        lines.push(format!("Папка: {}", installation.root.display()));
                        lines.push(format!("BAT-сценариев: {}", installation.batch_scripts.len()));
                        // Keep the discovery summary compact, but expose every
                        // discovered BAT scenario in the selector below.
                        for script in installation.batch_scripts.iter().take(5) {
                            lines.push(format!("  • {}", script.relative_path.display()));
                        }
                        for script in installation.batch_scripts.iter() {
                            script_choices.push((installation.clone(), script.clone()));
                        }
                    }
                    lines.join("\n")
                }
                Err(error) => {
                    logging::error("flowseal", &format!("read-only discovery failed: {error}"));
                    "Не удалось проверить стандартные папки Flowseal. Подробности — в ksz.log.".to_string()
                }
            };
            add_text(instance, PAGE_PROFILES, 135, "FLOWSEAL · ОСНОВНОЕ УПРАВЛЕНИЕ — service.bat", 20, 350, 600, 28, FONT_SMALL, false);
            add_text(instance, PAGE_PROFILES, 136, &flowseal_status, 20, 390, 760, 125, FONT_BODY, false);
            let choices_count = script_choices.len();
            let service_available = service_menu_target.is_some();
            let _ = FLOWSEAL_SERVICE_MENU_TARGET.set(Mutex::new(service_menu_target));
            let _ = FLOWSEAL_SCRIPT_CHOICES.set(Mutex::new(script_choices));
            FLOWSEAL_SCRIPT_COMBO = CreateWindowExW(0, wide("COMBOBOX").as_ptr(), wide("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST, 20, 520, 500, 220, PAGE_PROFILES, 510usize as Handle, instance, null_mut());
            if !FLOWSEAL_SCRIPT_COMBO.is_null() {
                let empty = wide("");
                SetWindowTheme(FLOWSEAL_SCRIPT_COMBO, empty.as_ptr(), empty.as_ptr());
                SendMessageW(FLOWSEAL_SCRIPT_COMBO, 0x0030, FONT_BODY as usize, 1);
                if let Some(choices) = FLOWSEAL_SCRIPT_CHOICES.get() {
                    if let Ok(choices) = choices.lock() {
                        let preferred_index = choices.iter()
                            .position(|(_, script)| {
                                script.relative_path.file_name().and_then(|name| name.to_str())
                                    .is_some_and(|name| name.eq_ignore_ascii_case("service.bat"))
                            })
                            .unwrap_or(0);
                        for (installation, script) in choices.iter() {
                            let installation_label = installation.root.file_name().and_then(|name| name.to_str()).unwrap_or("Flowseal");
                            let label = format!("{installation_label}  ·  {}", script.relative_path.display());
                            let label_wide = wide(&label);
                            SendMessageW(FLOWSEAL_SCRIPT_COMBO, CB_ADDSTRING, 0, label_wide.as_ptr() as isize);
                        }
                        if choices_count > 0 {
                            SendMessageW(FLOWSEAL_SCRIPT_COMBO, 0x014E, preferred_index, 0);
                        }
                    }
                }
            }
            FLOWSEAL_VALIDATE_BUTTON = CreateWindowExW(0, wide("BUTTON").as_ptr(), wide("Проверить сценарий").as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON | BS_FLAT, 540, 520, 220, 34, PAGE_PROFILES, 501usize as Handle, instance, null_mut());
            if !FLOWSEAL_VALIDATE_BUTTON.is_null() {
                let empty = wide("");
                SetWindowTheme(FLOWSEAL_VALIDATE_BUTTON, empty.as_ptr(), empty.as_ptr());
                SendMessageW(FLOWSEAL_VALIDATE_BUTTON, 0x0030, FONT_BODY as usize, 1);
            }
            logging::info("flowseal", &format!("read-only discovery complete; selectable BAT scripts={choices_count}"));
            FLOWSEAL_LAUNCH_BUTTON = CreateWindowExW(0, wide("BUTTON").as_ptr(), wide("Запустить сценарий").as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON, 540, 565, 220, 38, PAGE_PROFILES, 502usize as Handle, instance, null_mut());
            if !FLOWSEAL_LAUNCH_BUTTON.is_null() {
                let empty = wide("");
                SetWindowTheme(FLOWSEAL_LAUNCH_BUTTON, empty.as_ptr(), empty.as_ptr());
                SendMessageW(FLOWSEAL_LAUNCH_BUTTON, 0x0030, FONT_BODY as usize, 1);
            }
            FLOWSEAL_SERVICE_MENU_BUTTON = CreateWindowExW(0, wide("BUTTON").as_ptr(), wide(if service_available { "Открыть управление Flowseal (service.bat)" } else { "service.bat не найден" }).as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON, 20, 565, 490, 38, PAGE_PROFILES, 503usize as Handle, instance, null_mut());
            if !FLOWSEAL_SERVICE_MENU_BUTTON.is_null() {
                let empty = wide("");
                SetWindowTheme(FLOWSEAL_SERVICE_MENU_BUTTON, empty.as_ptr(), empty.as_ptr());
                SendMessageW(FLOWSEAL_SERVICE_MENU_BUTTON, 0x0030, FONT_BODY as usize, 1);
                if !service_available { EnableWindow(FLOWSEAL_SERVICE_MENU_BUTTON, 0); }
            }
            logging::info("flowseal", &format!("service.bat management menu {}", if service_available { "available" } else { "not found" }));

            // Subscriptions page.
            add_text(instance, PAGE_SUBSCRIPTIONS, 140, "ПОДПИСКИ И ИМПОРТ", 20, 18, 600, 34, FONT_HEADING, false);
            add_text(instance, PAGE_SUBSCRIPTIONS, 141, "Единая точка добавления VPN-ссылок и подписок.", 20, 72, 700, 30, FONT_BODY, false);
            add_text(instance, PAGE_SUBSCRIPTIONS, 142, "ПОДДЕРЖИВАЕМЫЕ ФОРМАТЫ", 20, 140, 400, 28, FONT_SMALL, false);
            add_text(instance, PAGE_SUBSCRIPTIONS, 143, "Импорт локального YAML-профиля (до 4 МиБ). Укажи полный путь к файлу:", 20, 182, 740, 42, FONT_BODY, false);
            PROFILE_IMPORT_PATH = CreateWindowExW(0, wide("EDIT").as_ptr(), wide("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL, 20, 235, 475, 34, PAGE_SUBSCRIPTIONS, 508usize as Handle, instance, null_mut());
            if !PROFILE_IMPORT_PATH.is_null() {
                let empty = wide("");
                SetWindowTheme(PROFILE_IMPORT_PATH, empty.as_ptr(), empty.as_ptr());
                SendMessageW(PROFILE_IMPORT_PATH, 0x0030, FONT_BODY as usize, 1);
            }
            PROFILE_BROWSE_BUTTON = CreateWindowExW(0, wide("BUTTON").as_ptr(), wide("Обзор…").as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON, 505, 235, 115, 34, PAGE_SUBSCRIPTIONS, 511usize as Handle, instance, null_mut());
            if !PROFILE_BROWSE_BUTTON.is_null() { let empty = wide(""); SetWindowTheme(PROFILE_BROWSE_BUTTON, empty.as_ptr(), empty.as_ptr()); SendMessageW(PROFILE_BROWSE_BUTTON, 0x0030, FONT_BODY as usize, 1); }
            add_button(instance, PAGE_SUBSCRIPTIONS, 506, "Импортировать YAML", 630, 235, 175, 34, FONT_BODY);
            add_text(instance, PAGE_SUBSCRIPTIONS, 144, "Профиль сохраняется в локальном хранилище. YAML пока не валидируется ядром Mihomo и не запускается.", 20, 292, 740, 54, FONT_SMALL, false);
            add_text(instance, PAGE_SUBSCRIPTIONS, 145, "Подписки по URL и автоматическое обновление будут отдельным этапом.", 20, 370, 740, 36, FONT_SMALL, false);

            // Diagnostics page: real action opens the active log directory.
            add_text(instance, PAGE_DIAGNOSTICS, 150, "ДИАГНОСТИКА", 20, 18, 600, 34, FONT_HEADING, false);
            add_text(instance, PAGE_DIAGNOSTICS, 151, "Один файл ksz.log. При каждом запуске предыдущая сессия перезаписывается.", 20, 72, 760, 48, FONT_BODY, false);
            let log_dir = log_path.parent().unwrap_or(log_path);
            let log_dir_text = format!("Папка: {}", log_dir.display());
            add_text(instance, PAGE_DIAGNOSTICS, 152, &log_dir_text, 20, 140, 760, 54, FONT_SMALL, false);
            DIAGNOSTICS_OPEN_BUTTON = CreateWindowExW(
                0, wide("BUTTON").as_ptr(), wide("Открыть папку логов").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                280, 365, 230, 42, hwnd, 400usize as Handle, instance, null_mut(),
            );
            if !DIAGNOSTICS_OPEN_BUTTON.is_null() {
                let empty = wide("");
                SetWindowTheme(DIAGNOSTICS_OPEN_BUTTON, empty.as_ptr(), empty.as_ptr());
                SendMessageW(DIAGNOSTICS_OPEN_BUTTON, 0x0030, FONT_BODY as usize, 1);
            }
            ShowWindow(DIAGNOSTICS_OPEN_BUTTON, SW_HIDE);
            add_text(instance, PAGE_DIAGNOSTICS, 153, "DEBUG: автоматически в debug-сборке; в Release включается переменной KSZ_DEBUG=1.", 20, 285, 760, 54, FONT_SMALL, false);
            add_text(instance, PAGE_DIAGNOSTICS, 154, "Вывод Flowseal (встроенный режим):", 20, 205, 760, 28, FONT_SMALL, false);
            FLOWSEAL_LOG_VIEW = CreateWindowExW(
                0, wide("EDIT").as_ptr(), wide("").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
                20, 235, 760, 300, PAGE_DIAGNOSTICS, 155usize as Handle, instance, null_mut(),
            );
            if !FLOWSEAL_LOG_VIEW.is_null() {
                let empty = wide("");
                SetWindowTheme(FLOWSEAL_LOG_VIEW, empty.as_ptr(), empty.as_ptr());
                SendMessageW(FLOWSEAL_LOG_VIEW, 0x0030, FONT_SMALL as usize, 1);
                SendMessageW(FLOWSEAL_LOG_VIEW, EM_LIMITTEXT, 100_000, 0);
            }
            add_text(instance, PAGE_DIAGNOSTICS, 156, "Секреты и ключи в строках вывода маскируются перед записью.", 20, 545, 760, 30, FONT_SMALL, false);

            // Settings page.
            add_text(instance, PAGE_SETTINGS, 160, "НАСТРОЙКИ", 20, 18, 600, 34, FONT_HEADING, false);
            add_text(instance, PAGE_SETTINGS, 161, "Параметры приложения", 20, 72, 700, 30, FONT_BODY, false);
            add_text(instance, PAGE_SETTINGS, 162, "ТЕМА", 20, 140, 300, 28, FONT_SMALL, false);
            add_text(instance, PAGE_SETTINGS, 163, "Тёмная тема KSZ активна. Переключатель светлой темы будет добавлен отдельно.", 20, 180, 740, 42, FONT_BODY, false);
            add_text(instance, PAGE_SETTINGS, 164, "РЕСУРСЫ", 20, 250, 300, 28, FONT_SMALL, false);
            add_text(instance, PAGE_SETTINGS, 165, "Режим экономии ресурсов снижает частоту фоновых проверок и отключает анимацию.", 20, 290, 740, 56, FONT_BODY, false);
            add_text(instance, PAGE_SETTINGS, 166, "СЕТЕВАЯ БЕЗОПАСНОСТЬ", 20, 390, 400, 28, FONT_SMALL, false);
            add_text(instance, PAGE_SETTINGS, 167, "Эта сборка не запускает движки и не меняет маршруты, DNS, прокси или службы Windows.", 20, 430, 740, 50, FONT_BODY, false);

            // Persist the resource-saver preference and reduce polling/animation when enabled.
            let resource_saver_path = log_dir.join("resource-saver.txt");
            let resource_saver_enabled = std::fs::read_to_string(&resource_saver_path)
                .map(|value| value.trim().eq_ignore_ascii_case("enabled"))
                .unwrap_or(false);
            RESOURCE_SAVER_ENABLED.store(resource_saver_enabled, Ordering::Relaxed);
            let resource_saver_text = wide("Экономия ресурсов: реже опрашивать движки и отключить анимацию");
            RESOURCE_SAVER_CHECKBOX = CreateWindowExW(
                0, wide("BUTTON").as_ptr(), resource_saver_text.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX | BS_FLAT,
                20, 350, 740, 28, PAGE_SETTINGS, 505usize as Handle, instance, null_mut(),
            );
            if !RESOURCE_SAVER_CHECKBOX.is_null() {
                let empty = wide("");
                SetWindowTheme(RESOURCE_SAVER_CHECKBOX, empty.as_ptr(), empty.as_ptr());
                SendMessageW(RESOURCE_SAVER_CHECKBOX, 0x0030, FONT_BODY as usize, 1);
                SendMessageW(
                    RESOURCE_SAVER_CHECKBOX,
                    BM_SETCHECK,
                    if resource_saver_enabled { BST_CHECKED } else { 0 },
                    0,
                );
            }
            let _ = RESOURCE_SAVER_PREF_PATH.set(resource_saver_path);

            // Persist the preferred BAT console mode. Execution remains disabled
            // until the supervised runner is implemented.
            add_text(instance, PAGE_SETTINGS, 168, "FLOWSEAL · РЕЖИМ ДОПОЛНИТЕЛЬНЫХ BAT", 20, 465, 500, 28, FONT_SMALL, false);
            let console_pref_path = log_dir.join("flowseal-console-mode.txt");
            let separate_console = std::fs::read_to_string(&console_pref_path)
                .map(|value| value.trim().eq_ignore_ascii_case("separate"))
                .unwrap_or(false);
            let checkbox_text = wide("Для дополнительных BAT: отдельная консоль (иначе — встроенный вывод KSZ)");
            FLOWSEAL_CONSOLE_CHECKBOX = CreateWindowExW(
                0, wide("BUTTON").as_ptr(), checkbox_text.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX | BS_FLAT,
                20, 503, 740, 34, hwnd, 500usize as Handle, instance, null_mut(),
            );
            if !FLOWSEAL_CONSOLE_CHECKBOX.is_null() {
                let empty = wide("");
                SetWindowTheme(FLOWSEAL_CONSOLE_CHECKBOX, empty.as_ptr(), empty.as_ptr());
                SendMessageW(FLOWSEAL_CONSOLE_CHECKBOX, 0x0030, FONT_BODY as usize, 1);
                SendMessageW(
                    FLOWSEAL_CONSOLE_CHECKBOX,
                    BM_SETCHECK,
                    if separate_console { BST_CHECKED } else { 0 },
                    0,
                );
            }
            let _ = FLOWSEAL_CONSOLE_PREF_PATH.set(console_pref_path);

            // Keep the log directory path alive for the ShellExecute action.
            let log_dir_wide = wide(log_dir.to_string_lossy().as_ref()).into_boxed_slice();
            LOG_DIR_PTR = Box::into_raw(log_dir_wide) as *const u16;

            let resource_saver = RESOURCE_SAVER_ENABLED.load(Ordering::Relaxed);
            SetTimer(hwnd, FLOWSEAL_POLL_TIMER, if resource_saver { 1000 } else { 250 }, None);
            SetTimer(hwnd, TELEMETRY_TIMER, if resource_saver { 3000 } else { 1000 }, None);
            update_live_telemetry();
            show_page(0);
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);

            let mut message: Message = std::mem::zeroed();
            loop {
                let result = GetMessageW(&mut message, null_mut(), 0, 0);
                if result == -1 {
                    return Err("Ошибка цикла обработки оконных сообщений".into());
                }
                if result == 0 { break; }
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        Ok(())
    }
}

fn log_path() -> Result<std::path::PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("current executable path: {e}"))?;
    let dir = exe
        .parent()
        .ok_or_else(|| "executable directory is unavailable".to_string())?;
    if dir.join("portable.flag").is_file() {
        return Ok(dir.join("data").join("logs").join("ksz.log"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return Ok(std::path::PathBuf::from(local)
            .join("KSZ")
            .join("logs")
            .join("ksz.log"));
    }
    Ok(dir.join("data").join("logs").join("ksz.log"))
}

fn main() {
    // The supervisor will pass this sink to engine adapters when runtime controls are wired.
    let _engine_event_sink = logging::EngineLogSink;

    let app_log_path = log_path().unwrap_or_else(|error| {
        eprintln!("KSZ Desktop: cannot resolve diagnostics path: {error}");
        std::path::PathBuf::from("data/logs/ksz.log")
    });
    if let Err(error) = logging::initialize(&app_log_path) {
        eprintln!("KSZ Desktop: cannot initialize diagnostics log: {error}");
    } else {
        logging::info(
            "app",
            &format!("startup; log file: {}", app_log_path.display()),
        );
        logging::debug("app", "verbose diagnostic logging enabled");
    }

    std::panic::set_hook(Box::new(|info| {
        let location = info
            .location()
            .map(|loc| format!("{}:{}", loc.file(), loc.line()))
            .unwrap_or_else(|| "location unavailable".to_string());
        logging::error(
            "panic",
            &format!("application panic at {location}; panic payload omitted"),
        );
    }));

    #[cfg(windows)]
    if let Err(error) = windows_app::run(&app_log_path) {
        logging::error("app", &format!("startup/runtime error: {error}"));
        eprintln!("KSZ Desktop: {error}");
        std::process::exit(1);
    }

    #[cfg(not(windows))]
    {
        logging::info("app", "preview shell is Windows-only");
        println!("KSZ Desktop preview shell is available on Windows 10/11 x64.");
    }

    logging::info("app", "shutdown");
}
