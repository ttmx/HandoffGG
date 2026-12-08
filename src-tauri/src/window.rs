//! System tray and the settings window.

use crate::app_state::SharedState;
use std::sync::atomic::Ordering;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::window::Color;
use tauri::{AppHandle, Manager, Theme, WebviewUrl, WebviewWindowBuilder, Wry};

/// Native pre-paint backgrounds matching the stylesheet's `--bg` for each scheme, so
/// resizing never flashes a mismatched color behind the webview.
const DARK_BACKGROUND: Color = Color(0x1b, 0x1d, 0x20, 0xff);
const LIGHT_BACKGROUND: Color = Color(0xf6, 0xf7, 0xf9, 0xff);

const TRAY_ID: &str = "main";

/// The tray menu; `update_version` adds an "Install update" entry at the top.
fn tray_menu(app: &AppHandle, update_version: Option<&str>) -> tauri::Result<Menu<Wry>> {
    let open = MenuItem::with_id(app, "open", "Open settings", true, None::<&str>)?;
    let check = MenuItem::with_id(app, "check_update", "Check for updates", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    match update_version {
        Some(version) => {
            let install = MenuItem::with_id(
                app,
                "install_update",
                format!("Install update v{version} and restart"),
                true,
                None::<&str>,
            )?;
            Menu::with_items(app, &[&install, &separator, &open, &check, &quit])
        }
        None if crate::updater::is_supported() => {
            Menu::with_items(app, &[&open, &check, &separator, &quit])
        }
        None => Menu::with_items(app, &[&open, &quit]),
    }
}

/// Show (or clear) the tray's "Install update" entry.
pub(crate) fn set_tray_update(app: &AppHandle, update_version: Option<&str>) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    if let Ok(menu) = tray_menu(app, update_version) {
        let _ = tray.set_menu(Some(menu));
    }
}

pub(crate) fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = tray_menu(app, None)?;

    // Left-click opens settings directly; the menu stays on right-click via
    // `show_menu_on_left_click(false)`.
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("HandoffGG")
        .menu(&menu)
        .show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }

    tray.on_menu_event(|app, event| match event.id.as_ref() {
        "open" => {
            let _ = show_main_window(app);
        }
        "check_update" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = crate::updater::check(&app, true).await;
            });
        }
        "install_update" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = crate::updater::install(&app).await;
            });
        }
        "quit" => app.exit(0),
        _ => {}
    })
    .on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = show_main_window(tray.app_handle());
        }
    })
    .build(app)?;

    Ok(())
}

pub(crate) fn show_main_window(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.show()?;
        window.set_focus()?;
    } else {
        if let Some(state) = app.try_state::<SharedState>() {
            state
                .settings_window_pending_show
                .store(true, Ordering::SeqCst);
        }
        // No explicit theme: the webview follows the system scheme and the stylesheet
        // carries both palettes. The window stays invisible until the frontend calls
        // `settings_ready`, so correcting the pre-paint background after creation
        // (the builder cannot know the system theme yet) never causes a flash.
        let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
            .title("HandoffGG")
            .inner_size(983.0, 667.0)
            .min_inner_size(760.0, 560.0)
            .decorations(false)
            .background_color(DARK_BACKGROUND)
            .visible(false)
            .build()?;
        if matches!(window.theme(), Ok(Theme::Light)) {
            let _ = window.set_background_color(Some(LIGHT_BACKGROUND));
        }
    }
    Ok(())
}
