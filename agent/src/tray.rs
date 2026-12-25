#[derive(Debug, Clone, Copy)]
pub enum TraySignal {
    Show,
    Hide,
    Toggle,
    Quit,
}

#[cfg(windows)]
mod win_tray {
    use super::TraySignal;
    use crate::config::data_dir;
    use crate::state::AgentMode;
    use crate::updater::UpdateManager;
    use raw_window_handle::{
        HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
    };
    use std::ffi::c_void;
    use std::num::NonZeroIsize;
    use std::process::Command;
    use std::sync::mpsc::{self, Sender};
    use tokio::sync::oneshot;
    use tracing::{info, warn};
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::Graphics::Gdi::{
        CreateSolidBrush, GetDC, GetDeviceCaps, ReleaseDC, LOGPIXELSX,
    };
    use windows_sys::Win32::System::LibraryLoader::{
        GetModuleHandleW, GetProcAddress, LoadLibraryW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetSystemMetrics, IsWindowVisible,
        PeekMessageW, RegisterClassW, SetForegroundWindow, SetWindowPos, ShowWindow,
        SystemParametersInfoW, TranslateMessage, HWND_TOPMOST, MSG, PM_REMOVE, SM_CXSCREEN,
        SM_CYSCREEN, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
        WA_INACTIVE, WM_ACTIVATE, WM_CLOSE, WNDCLASSW, WS_CLIPCHILDREN, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP,
    };
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    use wry::dpi::{PhysicalPosition, PhysicalSize};
    use wry::{Rect, WebContext, WebView, WebViewBuilder};

    const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_VALUE_NAME: &str = "LockInAgent";

    const POPUP_WIDTH: i32 = 368;
    const POPUP_HEIGHT: i32 = 576;

    pub fn is_autostart_enabled() -> bool {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        hkcu.open_subkey(RUN_SUBKEY)
            .ok()
            .and_then(|key| key.get_value::<String, _>(RUN_VALUE_NAME).ok())
            .is_some()
    }

    pub fn set_autostart(enabled: bool) -> Result<(), String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu
            .create_subkey(RUN_SUBKEY)
            .map_err(|e| e.to_string())?;
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let cmd = format!("\"{}\" --tunnel --silent", exe.display());
            key.set_value(RUN_VALUE_NAME, &cmd)
                .map_err(|e| e.to_string())?;
        } else {
            let _ = key.delete_value(RUN_VALUE_NAME);
        }
        Ok(())
    }

    pub fn open_in_browser(url: &str) {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(0x0800_0000)
            .spawn();
    }

    pub fn open_logs() {
        let log_path = data_dir().join("lockin.log");
        if log_path.exists() {
            let _ = Command::new("notepad.exe").arg(log_path).spawn();
        } else {
            open_data_dir();
        }
    }

    pub fn open_data_dir() {
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = Command::new("explorer.exe").arg(dir).spawn();
    }

    use std::os::windows::process::CommandExt;

    /// Enables native Windows 10/11 Dark Mode for right-click tray context menus (like Riot Vanguard).
    fn enable_windows_dark_menus() {
        unsafe {
            let uxtheme_name: Vec<u16> = "uxtheme.dll\0".encode_utf16().collect();
            let hmod = LoadLibraryW(uxtheme_name.as_ptr());
            if hmod.is_null() {
                return;
            }
            // Ordinal 135: SetPreferredAppMode(AllowDark = 1)
            if let Some(proc_ptr) = GetProcAddress(hmod, 135usize as *const u8) {
                let func: extern "system" fn(i32) -> i32 = std::mem::transmute(proc_ptr);
                let _ = func(1);
            }
            // Ordinal 136: FlushMenuThemes()
            if let Some(proc_ptr) = GetProcAddress(hmod, 136usize as *const u8) {
                let func: extern "system" fn() = std::mem::transmute(proc_ptr);
                func();
            }
        }
    }

    /// Generates a crisp 32x32 RGBA Hextech LockIn tray icon.
    fn build_hextech_icon() -> Icon {
        const SIZE: usize = 32;
        let mut rgba = vec![0u8; SIZE * SIZE * 4];

        let set_px = |buf: &mut [u8], x: usize, y: usize, r: u8, g: u8, b: u8, a: u8| {
            let idx = (y * SIZE + x) * 4;
            buf[idx] = r;
            buf[idx + 1] = g;
            buf[idx + 2] = b;
            buf[idx + 3] = a;
        };

        for y in 0..SIZE {
            for x in 0..SIZE {
                let dx = (x as f32 - 15.5).abs();
                let dy = (y as f32 - 15.5).abs();
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= 14.5 {
                    if dist >= 12.2 {
                        set_px(&mut rgba, x, y, 200, 170, 110, 255);
                    } else {
                        set_px(&mut rgba, x, y, 14, 20, 32, 255);
                    }
                }
            }
        }

        let draw_thick = |buf: &mut [u8], cx: i32, cy: i32| {
            for oy in -1..=1 {
                for ox in -1..=1 {
                    let px = cx + ox;
                    let py = cy + oy;
                    if (0..SIZE as i32).contains(&px) && (0..SIZE as i32).contains(&py) {
                        set_px(buf, px as usize, py as usize, 20, 216, 165, 255);
                    }
                }
            }
        };

        for i in 0..=5 {
            draw_thick(&mut rgba, 9 + i, 16 + i);
        }
        for i in 0..=9 {
            draw_thick(&mut rgba, 14 + i, 21 - (i * 10 / 9));
        }

        Icon::from_rgba(rgba, SIZE as u32, SIZE as u32).expect("valid 32x32 icon")
    }

    struct Win32Handle(HWND);

    impl HasWindowHandle for Win32Handle {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let nz = NonZeroIsize::new(self.0 as isize).ok_or(HandleError::Unavailable)?;
            let handle = Win32WindowHandle::new(nz);
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
        }
    }

    unsafe extern "system" fn popup_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_CLOSE => {
                unsafe {
                    ShowWindow(hwnd, SW_HIDE);
                }
                0
            }
            WM_ACTIVATE => {
                let state = (wparam & 0xFFFF) as u32;
                if state == WA_INACTIVE {
                    unsafe {
                        ShowWindow(hwnd, SW_HIDE);
                    }
                }
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    fn system_dpi_scale() -> f32 {
        unsafe {
            let hdc = GetDC(std::ptr::null_mut());
            if hdc.is_null() {
                return 1.0;
            }
            let dpi = GetDeviceCaps(hdc, LOGPIXELSX as i32);
            ReleaseDC(std::ptr::null_mut(), hdc);
            if dpi > 0 {
                (dpi as f32 / 96.0).clamp(1.0, 2.5)
            } else {
                1.0
            }
        }
    }

    fn compute_popup_rect() -> (i32, i32, i32, i32) {
        let scale = system_dpi_scale();
        let w = (POPUP_WIDTH as f32 * scale).round() as i32;
        let h = (POPUP_HEIGHT as f32 * scale).round() as i32;
        let margin = (12.0 * scale).round() as i32;
        unsafe {
            let mut work: RECT = std::mem::zeroed();
            if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut _ as *mut c_void, 0) != 0
            {
                let x = (work.right - w - margin).max(work.left + 8);
                let y = (work.bottom - h - margin).max(work.top + 8);
                return (x, y, w, h);
            }
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            ((sw - w - margin).max(0), (sh - h - margin * 4).max(0), w, h)
        }
    }

    fn create_popup_window() -> Option<HWND> {
        unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            let class_name: Vec<u16> = "LockInTrayPopupClass\0".encode_utf16().collect();

            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(popup_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: CreateSolidBrush(0x0012_0F0E), // #0e0f12 BGR
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let (x, y, w, h) = compute_popup_rect();
            let title: Vec<u16> = "LockIn\0".encode_utf16().collect();

            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_CLIPCHILDREN,
                x,
                y,
                w,
                h,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return None;
            }

            // Windows 11 native dark mode + rounded corners + subtle border
            let dark: u32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                20, // DWMWA_USE_IMMERSIVE_DARK_MODE
                &dark as *const _ as *const c_void,
                std::mem::size_of::<u32>() as u32,
            );
            let corner_round: u32 = 2; // DWMWCP_ROUND
            let _ = DwmSetWindowAttribute(
                hwnd,
                33, // DWMWA_WINDOW_CORNER_PREFERENCE
                &corner_round as *const _ as *const c_void,
                std::mem::size_of::<u32>() as u32,
            );

            Some(hwnd)
        }
    }

    fn show_popup(hwnd: HWND) {
        unsafe {
            let (x, y, w, h) = compute_popup_rect();
            SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_SHOWWINDOW | SWP_NOACTIVATE);
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
    }

    fn hide_popup(hwnd: HWND) {
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
        }
    }

    fn toggle_popup(hwnd: HWND) {
        unsafe {
            if IsWindowVisible(hwnd) != 0 {
                hide_popup(hwnd);
            } else {
                show_popup(hwnd);
            }
        }
    }

    fn create_webview_for_popup(hwnd: HWND, tray_ui_url: &str) -> Option<(WebContext, WebView)> {
        let wv_dir = data_dir().join("webview2");
        let _ = std::fs::create_dir_all(&wv_dir);
        let mut ctx = WebContext::new(Some(wv_dir));
        let handle = Win32Handle(hwnd);

        let (_, _, phys_w, phys_h) = compute_popup_rect();
        let webview = WebViewBuilder::with_web_context(&mut ctx)
            .with_url(tray_ui_url)
            .with_background_color((10, 10, 10, 255))
            .with_bounds(Rect {
                position: PhysicalPosition::new(0, 0).into(),
                size: PhysicalSize::new(phys_w, phys_h).into(),
            })
            .build_as_child(&handle)
            .ok()?;

        Some((ctx, webview))
    }

    pub fn spawn_tray(
        mode: AgentMode,
        tray_ui_url: String,
        pair_page_url: String,
        local_app_url: String,
        show_on_start: bool,
        updater: UpdateManager,
        rt: tokio::runtime::Handle,
        shutdown_tx: oneshot::Sender<()>,
    ) -> Sender<TraySignal> {
        let (signal_tx, signal_rx) = mpsc::channel::<TraySignal>();

        std::thread::spawn(move || {
            enable_windows_dark_menus();

            let mode_label = match mode {
                AgentMode::Mock => "Mock Mode",
                AgentMode::Live => "Live LCU",
            };

            let header = MenuItem::new(format!("LockIn v{}", env!("CARGO_PKG_VERSION")), false, None);
            let show_panel = MenuItem::new("Pokaż panel i kod QR", true, None);
            let check_update = MenuItem::new("Sprawdź aktualizacje", true, None);
            let save_logs = MenuItem::new("Zapisz / otwórz logi...", true, None);

            let autostart = CheckMenuItem::new(
                "Uruchamiaj z Windows",
                true,
                is_autostart_enabled(),
                None,
            );
            let open_preview = MenuItem::new("Otwórz podgląd w przeglądarce", true, None);
            let open_qr_browser = MenuItem::new("Otwórz kod QR w przeglądarce", true, None);
            let open_folder = MenuItem::new("Otwórz folder danych", true, None);

            let advanced = Submenu::new("Zaawansowane", true);
            let _ = advanced.append(&autostart);
            let _ = advanced.append(&PredefinedMenuItem::separator());
            let _ = advanced.append(&open_preview);
            let _ = advanced.append(&open_qr_browser);
            let _ = advanced.append(&open_folder);

            let quit = MenuItem::new("Zakończ", true, None);

            let menu = Menu::new();
            let _ = menu.append(&header);
            let _ = menu.append(&PredefinedMenuItem::separator());
            let _ = menu.append(&show_panel);
            let _ = menu.append(&check_update);
            let _ = menu.append(&save_logs);
            let _ = menu.append(&advanced);
            let _ = menu.append(&PredefinedMenuItem::separator());
            let _ = menu.append(&quit);

            let icon = build_hextech_icon();
            let _tray = match TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .with_tooltip(format!("LockIn ({mode_label}) — Kliknij aby otworzyć panel"))
                .with_icon(icon)
                .build()
            {
                Ok(t) => {
                    info!("Windows System Tray initialized (dark mode)");
                    t
                }
                Err(err) => {
                    warn!("Could not create Windows System Tray icon: {err}");
                    return;
                }
            };

            // Create native Riot Vanguard-style WebView2 flyout window
            let popup_hwnd = create_popup_window();
            let _webview_guard = popup_hwnd.and_then(|hwnd| {
                let res = create_webview_for_popup(hwnd, &tray_ui_url);
                if res.is_none() {
                    warn!("WebView2 unavailable; left-click will open browser /pair page");
                }
                res
            });

            if show_on_start {
                if let (Some(hwnd), true) = (popup_hwnd, _webview_guard.is_some()) {
                    show_popup(hwnd);
                }
            }

            let show_panel_id = show_panel.id().clone();
            let check_update_id = check_update.id().clone();
            let save_logs_id = save_logs.id().clone();
            let autostart_id = autostart.id().clone();
            let open_preview_id = open_preview.id().clone();
            let open_qr_browser_id = open_qr_browser.id().clone();
            let open_folder_id = open_folder.id().clone();
            let quit_id = quit.id().clone();

            let mut shutdown_tx = Some(shutdown_tx);
            let menu_rx = MenuEvent::receiver();
            let tray_rx = TrayIconEvent::receiver();
            let has_webview = _webview_guard.is_some();

            unsafe {
                let mut msg: MSG = std::mem::zeroed();
                loop {
                    while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }

                    while let Ok(sig) = signal_rx.try_recv() {
                        match sig {
                            TraySignal::Show => {
                                if let (Some(hwnd), true) = (popup_hwnd, has_webview) {
                                    show_popup(hwnd);
                                } else {
                                    open_in_browser(&pair_page_url);
                                }
                            }
                            TraySignal::Hide => {
                                if let Some(hwnd) = popup_hwnd {
                                    hide_popup(hwnd);
                                }
                            }
                            TraySignal::Toggle => {
                                if let (Some(hwnd), true) = (popup_hwnd, has_webview) {
                                    toggle_popup(hwnd);
                                } else {
                                    open_in_browser(&pair_page_url);
                                }
                            }
                            TraySignal::Quit => {
                                if let Some(tx) = shutdown_tx.take() {
                                    let _ = tx.send(());
                                }
                                return;
                            }
                        }
                    }

                    while let Ok(ev) = tray_rx.try_recv() {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = ev
                        {
                            if let (Some(hwnd), true) = (popup_hwnd, has_webview) {
                                toggle_popup(hwnd);
                            } else {
                                open_in_browser(&pair_page_url);
                            }
                        }
                    }

                    while let Ok(ev) = menu_rx.try_recv() {
                        if ev.id == show_panel_id {
                            if let (Some(hwnd), true) = (popup_hwnd, has_webview) {
                                show_popup(hwnd);
                            } else {
                                open_in_browser(&pair_page_url);
                            }
                        } else if ev.id == check_update_id {
                            let upd = updater.clone();
                            rt.spawn(async move {
                                let _ = upd.check_now().await;
                            });
                            if let (Some(hwnd), true) = (popup_hwnd, has_webview) {
                                show_popup(hwnd);
                            } else {
                                open_in_browser(&pair_page_url);
                            }
                        } else if ev.id == save_logs_id {
                            open_logs();
                        } else if ev.id == autostart_id {
                            let desired = autostart.is_checked();
                            let _ = set_autostart(desired);
                        } else if ev.id == open_preview_id {
                            open_in_browser(&local_app_url);
                        } else if ev.id == open_qr_browser_id {
                            open_in_browser(&pair_page_url);
                        } else if ev.id == open_folder_id {
                            open_data_dir();
                        } else if ev.id == quit_id {
                            info!("Quit selected from System Tray");
                            if let Some(tx) = shutdown_tx.take() {
                                let _ = tx.send(());
                            }
                            return;
                        }
                    }

                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
            }
        });

        signal_tx
    }
}

#[cfg(windows)]
pub use win_tray::{
    is_autostart_enabled, open_data_dir, open_in_browser, open_logs, set_autostart, spawn_tray,
};

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}
#[cfg(not(windows))]
pub fn set_autostart(_enabled: bool) -> Result<(), String> {
    Ok(())
}
#[cfg(not(windows))]
pub fn open_in_browser(_url: &str) {}
#[cfg(not(windows))]
pub fn open_logs() {}
#[cfg(not(windows))]
pub fn open_data_dir() {}
#[cfg(not(windows))]
pub fn spawn_tray(
    _mode: crate::state::AgentMode,
    _tray_ui_url: String,
    _pair_page_url: String,
    _local_app_url: String,
    _show_on_start: bool,
    _updater: crate::updater::UpdateManager,
    _rt: tokio::runtime::Handle,
    _shutdown_tx: tokio::sync::oneshot::Sender<()>,
) -> std::sync::mpsc::Sender<TraySignal> {
    let (tx, _rx) = std::sync::mpsc::channel();
    tx
}
