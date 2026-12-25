#[cfg(windows)]
mod win_tray {
    use crate::state::AgentMode;
    use std::process::Command;
    use tokio::sync::oneshot;
    use tracing::{info, warn};
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
    };
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_VALUE_NAME: &str = "LockInAgent";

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
            let cmd = format!("\"{}\"", exe.display());
            key.set_value(RUN_VALUE_NAME, &cmd)
                .map_err(|e| e.to_string())?;
        } else {
            let _ = key.delete_value(RUN_VALUE_NAME);
        }
        Ok(())
    }

    fn open_in_browser(url: &str) {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }

    /// Generates a crisp 32x32 RGBA Hextech LockIn tray icon without external asset files.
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
                // Rounded obsidian badge
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= 14.5 {
                    if dist >= 12.2 {
                        // Gold Hextech ring (#c8aa6e)
                        set_px(&mut rgba, x, y, 200, 170, 110, 255);
                    } else {
                        // Deep obsidian fill (#0e1420)
                        set_px(&mut rgba, x, y, 14, 20, 32, 255);
                    }
                }
            }
        }

        // Draw crisp cyan checkmark (#0ac8b9)
        let draw_thick = |buf: &mut [u8], cx: i32, cy: i32| {
            for oy in -1..=1 {
                for ox in -1..=1 {
                    let px = cx + ox;
                    let py = cy + oy;
                    if (0..SIZE as i32).contains(&px) && (0..SIZE as i32).contains(&py) {
                        set_px(buf, px as usize, py as usize, 10, 200, 185, 255);
                    }
                }
            }
        };

        // Left leg: (9, 16) -> (14, 21)
        for i in 0..=5 {
            draw_thick(&mut rgba, 9 + i, 16 + i);
        }
        // Right leg: (14, 21) -> (23, 11)
        for i in 0..=9 {
            draw_thick(&mut rgba, 14 + i, 21 - (i * 10 / 9));
        }

        Icon::from_rgba(rgba, SIZE as u32, SIZE as u32).expect("valid 32x32 icon")
    }

    pub fn spawn_tray(
        mode: AgentMode,
        pair_page_url: String,
        local_app_url: String,
        shutdown_tx: oneshot::Sender<()>,
    ) {
        std::thread::spawn(move || {
            let mode_label = match mode {
                AgentMode::Mock => "Mock Mode",
                AgentMode::Live => "Live LCU",
            };

            let header = MenuItem::new(
                format!("LockIn v{} ({mode_label})", env!("CARGO_PKG_VERSION")),
                false,
                None,
            );
            let show_qr = MenuItem::new("Show QR Code & Pairing", true, None);
            let open_preview = MenuItem::new("Open App in Browser", true, None);
            let autostart = CheckMenuItem::new(
                "Start with Windows",
                true,
                is_autostart_enabled(),
                None,
            );
            let quit = MenuItem::new("Quit LockIn", true, None);

            let menu = Menu::new();
            let _ = menu.append(&header);
            let _ = menu.append(&PredefinedMenuItem::separator());
            let _ = menu.append(&show_qr);
            let _ = menu.append(&open_preview);
            let _ = menu.append(&PredefinedMenuItem::separator());
            let _ = menu.append(&autostart);
            let _ = menu.append(&PredefinedMenuItem::separator());
            let _ = menu.append(&quit);

            let icon = build_hextech_icon();
            let _tray = match TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip(format!("LockIn Agent ({mode_label}) — Click for QR"))
                .with_icon(icon)
                .build()
            {
                Ok(t) => {
                    info!("Windows System Tray icon initialized");
                    t
                }
                Err(err) => {
                    warn!("Could not create Windows System Tray icon: {err}");
                    return;
                }
            };

            let show_qr_id = show_qr.id().clone();
            let open_preview_id = open_preview.id().clone();
            let autostart_id = autostart.id().clone();
            let quit_id = quit.id().clone();

            let mut shutdown_tx = Some(shutdown_tx);
            let menu_rx = MenuEvent::receiver();
            let tray_rx = TrayIconEvent::receiver();

            // Standard Win32 message pump + tray/menu event handling on the owning thread
            unsafe {
                let mut msg: MSG = std::mem::zeroed();
                loop {
                    while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }

                    while let Ok(ev) = tray_rx.try_recv() {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = ev
                        {
                            open_in_browser(&pair_page_url);
                        }
                    }

                    while let Ok(ev) = menu_rx.try_recv() {
                        if ev.id == show_qr_id {
                            open_in_browser(&pair_page_url);
                        } else if ev.id == open_preview_id {
                            open_in_browser(&local_app_url);
                        } else if ev.id == autostart_id {
                            let desired = autostart.is_checked();
                            match set_autostart(desired) {
                                Ok(()) => info!(enabled = desired, "Updated Windows autostart"),
                                Err(err) => warn!("Failed to update Windows autostart: {err}"),
                            }
                        } else if ev.id == quit_id {
                            info!("Quit selected from System Tray");
                            if let Some(tx) = shutdown_tx.take() {
                                let _ = tx.send(());
                            }
                            return;
                        }
                    }

                    std::thread::sleep(std::time::Duration::from_millis(40));
                }
            }
        });
    }
}

#[cfg(windows)]
pub use win_tray::spawn_tray;

#[cfg(not(windows))]
pub fn spawn_tray(
    _mode: crate::state::AgentMode,
    _pair_page_url: String,
    _local_app_url: String,
    _shutdown_tx: tokio::sync::oneshot::Sender<()>,
) {
}
