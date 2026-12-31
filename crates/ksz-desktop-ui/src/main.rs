#![cfg_attr(windows, windows_subsystem = "windows")]

mod logging;

#[cfg(windows)]
mod windows_app {
    use crate::logging;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    type Handle = *mut c_void;
    type WParam = usize;
    type LParam = isize;
    type LResult = isize;

    const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;
    const WM_DESTROY: u32 = 0x0002;
    const SW_SHOW: i32 = 5;

    #[allow(dead_code)]
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[allow(dead_code)]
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

    #[allow(dead_code)]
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

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassW(class: *const WindowClassW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Handle,
            menu: Handle,
            instance: Handle,
            param: *mut c_void,
        ) -> Handle;
        fn DefWindowProcW(hwnd: Handle, message: u32, w_param: WParam, l_param: LParam) -> LResult;
        fn ShowWindow(hwnd: Handle, command: i32) -> i32;
        fn UpdateWindow(hwnd: Handle) -> i32;
        fn GetMessageW(message: *mut Message, hwnd: Handle, min: u32, max: u32) -> i32;
        fn TranslateMessage(message: *const Message) -> i32;
        fn DispatchMessageW(message: *const Message) -> LResult;
        fn PostQuitMessage(exit_code: i32);
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(module_name: *const u16) -> Handle;
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe extern "system" fn window_proc(
        hwnd: Handle,
        message: u32,
        w_param: WParam,
        l_param: LParam,
    ) -> LResult {
        if message == WM_DESTROY {
            logging::info("ui", "main window closed");
            PostQuitMessage(0);
            return 0;
        }
        DefWindowProcW(hwnd, message, w_param, l_param)
    }

    unsafe fn add_label(
        instance: Handle,
        parent: Handle,
        label: &str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) {
        let class = wide("STATIC");
        let text = wide(label);
        CreateWindowExW(
            0,
            class.as_ptr(),
            text.as_ptr(),
            WS_CHILD | WS_VISIBLE,
            x,
            y,
            width,
            height,
            parent,
            null_mut(),
            instance,
            null_mut(),
        );
    }

    pub fn run() -> Result<(), String> {
        logging::info("ui", "creating main window");
        unsafe {
            let instance = GetModuleHandleW(null());
            if instance.is_null() {
                return Err("Не удалось получить дескриптор приложения".into());
            }

            let class_name = wide("KSZDesktopPreviewWindow");
            let window_title = wide("KSZ Desktop — preview");
            let class = WindowClassW {
                style: 0,
                wnd_proc: Some(window_proc),
                class_extra: 0,
                window_extra: 0,
                instance,
                icon: null_mut(),
                cursor: null_mut(),
                background: 6usize as Handle,
                menu_name: null(),
                class_name: class_name.as_ptr(),
            };
            if RegisterClassW(&class) == 0 {
                return Err("Не удалось зарегистрировать класс окна".into());
            }

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                window_title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                820,
                610,
                null_mut(),
                null_mut(),
                instance,
                null_mut(),
            );
            if hwnd.is_null() {
                return Err("Не удалось создать окно KSZ Desktop".into());
            }

            add_label(instance, hwnd, "KSZ DESKTOP", 32, 28, 720, 42);
            add_label(
                instance,
                hwnd,
                "DPI и VPN — независимые движки управления",
                32,
                78,
                720,
                28,
            );
            add_label(instance, hwnd, "РЕЖИМЫ РАБОТЫ", 32, 142, 720, 26);
            add_label(
                instance,
                hwnd,
                "DPI ONLY     — только Flowseal DPI",
                48,
                184,
                680,
                30,
            );
            add_label(
                instance,
                hwnd,
                "DPI + VPN    — Flowseal и VPN вместе",
                48,
                226,
                680,
                30,
            );
            add_label(
                instance,
                hwnd,
                "VPN ONLY     — только VPN-движок",
                48,
                268,
                680,
                30,
            );
            add_label(instance, hwnd, "СОСТОЯНИЕ", 32, 342, 720, 26);
            add_label(
                instance,
                hwnd,
                "Flowseal: обнаружение доступно; запуск ещё не подключён",
                48,
                382,
                700,
                28,
            );
            add_label(
                instance,
                hwnd,
                "Mihomo: адаптер ещё не реализован",
                48,
                418,
                700,
                28,
            );
            add_label(instance, hwnd, "ДИАГНОСТИКА", 32, 462, 720, 26);
            add_label(
                instance,
                hwnd,
                "Единый файл диагностики: перезаписывается при каждом запуске",
                48,
                498,
                740,
                28,
            );
            add_label(
                instance,
                hwnd,
                "PREVIEW BUILD — сетевые изменения и управление процессами отключены",
                32,
                548,
                740,
                30,
            );

            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);

            let mut message: Message = std::mem::zeroed();
            loop {
                let result = GetMessageW(&mut message, null_mut(), 0, 0);
                if result == -1 {
                    return Err("Ошибка цикла обработки оконных сообщений".into());
                }
                if result == 0 {
                    break;
                }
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

    match log_path().and_then(|path| logging::initialize(&path).map(|_| path)) {
        Ok(path) => {
            logging::info("app", &format!("startup; log file: {}", path.display()));
            logging::debug("app", "verbose diagnostic logging enabled");
        }
        Err(error) => eprintln!("KSZ Desktop: cannot initialize diagnostics log: {error}"),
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
    if let Err(error) = windows_app::run() {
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
