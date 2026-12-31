#![cfg_attr(windows, windows_subsystem = "windows")]

mod logging;

#[cfg(windows)]
#[rustfmt::skip]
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
    const SS_LEFT: u32 = 0x0000;
    const SS_CENTER: u32 = 0x0001;
    const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;
    const WM_DESTROY: u32 = 0x0002;
    const WM_CTLCOLORSTATIC: u32 = 0x0138;
    const SW_SHOW: i32 = 5;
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

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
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
        fn GetDlgCtrlID(hwnd: Handle) -> i32;
        fn SendMessageW(hwnd: Handle, message: u32, w_param: WParam, l_param: LParam) -> LResult;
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

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(module_name: *const u16) -> Handle;
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn color_for(id: i32) -> (u32, u32, Handle) {
        unsafe {
            match id {
                1..=9 | 100 => (COLOR_MUTED, COLOR_SIDEBAR, BRUSH_SIDEBAR),
                101..=105 => (COLOR_TEXT, COLOR_PANEL, BRUSH_PANEL),
                106..=107 => (COLOR_TEXT, COLOR_PANEL_ALT, BRUSH_PANEL_ALT),
                20..=22 => (COLOR_ACCENT, COLOR_PANEL, BRUSH_PANEL),
                30..=32 => (COLOR_TEXT, COLOR_PANEL, BRUSH_PANEL),
                40 | 41 => (COLOR_GREEN, COLOR_PANEL_ALT, BRUSH_PANEL_ALT),
                42 => (COLOR_AMBER, COLOR_PANEL_ALT, BRUSH_PANEL_ALT),
                50 | 51 => (COLOR_TEXT, COLOR_PANEL_ALT, BRUSH_PANEL_ALT),
                60 => (COLOR_MUTED, COLOR_BG, BRUSH_BG),
                61 => (COLOR_ACCENT, COLOR_BG, BRUSH_BG),
                _ => (COLOR_TEXT, COLOR_BG, BRUSH_BG),
            }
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
            WM_DESTROY => {
                logging::info("ui", "main window closed");
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, message, w_param, l_param),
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

    pub fn run() -> Result<(), String> {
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

            let hwnd = CreateWindowExW(
                0, class_name.as_ptr(), window_title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT, CW_USEDEFAULT, 1120, 790,
                null_mut(), null_mut(), instance, null_mut(),
            );
            if hwnd.is_null() {
                return Err("Не удалось создать окно KSZ Desktop".into());
            }

            // Background surfaces are static controls; text is layered above them.
            add_text(instance, hwnd, 100, "", 0, 0, 245, 740, null_mut(), false);
            add_text(instance, hwnd, 101, "", 260, 238, 250, 140, null_mut(), false);
            add_text(instance, hwnd, 102, "", 520, 238, 250, 140, null_mut(), false);
            add_text(instance, hwnd, 103, "", 780, 238, 250, 140, null_mut(), false);
            add_text(instance, hwnd, 104, "", 260, 434, 370, 140, null_mut(), false);
            add_text(instance, hwnd, 105, "", 645, 434, 385, 140, null_mut(), false);
            add_text(instance, hwnd, 106, "", 260, 598, 770, 88, null_mut(), false);

            // Sidebar
            add_text(instance, hwnd, 1, "K  K S Z", 26, 28, 205, 48, FONT_TITLE, false);
            add_text(instance, hwnd, 2, "DESKTOP CONTROL", 29, 77, 190, 24, FONT_SMALL, false);
            add_text(instance, hwnd, 3, "ОБЗОР", 30, 151, 190, 30, FONT_BODY, false);
            add_text(instance, hwnd, 4, "ПРОФИЛИ", 30, 205, 190, 30, FONT_BODY, false);
            add_text(instance, hwnd, 5, "ПОДПИСКИ", 30, 259, 190, 30, FONT_BODY, false);
            add_text(instance, hwnd, 6, "ДИАГНОСТИКА", 30, 313, 190, 30, FONT_BODY, false);
            add_text(instance, hwnd, 7, "НАСТРОЙКИ", 30, 367, 190, 30, FONT_BODY, false);
            add_text(instance, hwnd, 8, "СИСТЕМА", 30, 610, 190, 22, FONT_SMALL, false);
            add_text(instance, hwnd, 9, "Windows 10 / 11 · x64", 30, 640, 190, 26, FONT_SMALL, false);

            // Main header
            add_text(instance, hwnd, 20, "ПАНЕЛЬ УПРАВЛЕНИЯ", 270, 34, 570, 34, FONT_SMALL, false);
            add_text(instance, hwnd, 21, "Добро пожаловать в KSZ", 270, 65, 690, 48, FONT_TITLE, false);
            add_text(instance, hwnd, 22, "Раздельное управление DPI и VPN — в одном окне", 272, 119, 720, 28, FONT_BODY, false);

            // Mode cards
            add_text(instance, hwnd, 30, "РЕЖИМЫ РАБОТЫ", 270, 180, 400, 32, FONT_HEADING, false);
            add_text(instance, hwnd, 31, "Выбор режима появится после подключения движков.", 270, 213, 720, 25, FONT_SMALL, false);
            add_text(instance, hwnd, 32, "DPI ONLY\nFlowseal DPI\nТолько обход DPI", 270, 254, 245, 112, FONT_BODY, false);
            add_text(instance, hwnd, 40, "DPI + VPN\nFlowseal + Mihomo\nСовместная работа двух движков", 530, 254, 245, 112, FONT_BODY, false);
            add_text(instance, hwnd, 42, "VPN ONLY\nMihomo VPN\nБез запуска Flowseal", 790, 254, 245, 112, FONT_BODY, false);

            // Engine status
            add_text(instance, hwnd, 30, "СОСТОЯНИЕ ДВИЖКОВ", 270, 405, 430, 32, FONT_HEADING, false);
            add_text(instance, hwnd, 40, "FLOWSEAL DPI\nОбнаружение установки: доступно\nЗапуск и остановка: пока не подключены", 270, 450, 365, 116, FONT_BODY, false);
            add_text(instance, hwnd, 41, "MIHOMO VPN\nДвижок: ещё не подключён\nПодключение и управление: в разработке", 655, 450, 380, 116, FONT_BODY, false);

            // Diagnostics strip and honest preview state
            add_text(instance, hwnd, 50, "ДИАГНОСТИКА", 270, 610, 250, 30, FONT_HEADING, false);
            add_text(instance, hwnd, 51, "Единый ksz.log · перезапись при запуске · DEBUG доступен в debug-сборке", 270, 646, 740, 30, FONT_SMALL, false);
            add_text(instance, hwnd, 60, "ПРЕДПРОСМОТР 0.1.0  ·  СЕТЕВЫЕ ДЕЙСТВИЯ ОТКЛЮЧЕНЫ", 270, 704, 740, 26, FONT_SMALL, false);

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
