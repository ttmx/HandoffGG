//! Self-update from GitHub Releases via `tauri-plugin-updater`.
//!
//! HandoffGG mostly lives in the tray (autostart launches it hidden), so update checks
//! run in the background rather than when the settings window opens: shortly after
//! startup and then periodically. A found update is announced with a desktop
//! notification, a tray menu entry and an `update-available` event for the settings
//! window; nothing is installed until the user asks for it, because installing
//! restarts the app.

use crate::app_state::{push_event, SharedState};
use crate::models::DiagnosticEvent;
use parking_lot::Mutex;
use serde::Serialize;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_updater::{Update, UpdaterExt};

/// Emitted to the settings window with an [`UpdateInfo`] payload.
pub(crate) const UPDATE_AVAILABLE_EVENT: &str = "update-available";

const FIRST_CHECK_DELAY: Duration = Duration::from_secs(60);
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    pub notes: Option<String>,
}

impl UpdateInfo {
    fn from_update(update: &Update) -> Self {
        Self {
            version: update.version.clone(),
            current_version: update.current_version.clone(),
            notes: update.body.clone(),
        }
    }
}

/// The most recently found update, kept so the tray entry and the settings window can
/// install it without checking again.
#[derive(Default)]
pub(crate) struct UpdaterState {
    available: Mutex<Option<Update>>,
    installing: Mutex<bool>,
}

/// Whether this install can update itself. On Linux only the AppImage can (the updater
/// replaces the file `$APPIMAGE` points at); packaged installs such as the AUR one are
/// updated by the package manager, so they never check or offer updates.
pub(crate) fn is_supported() -> bool {
    !cfg!(target_os = "linux") || std::env::var_os("APPIMAGE").is_some()
}

/// Start the background check loop. Debug builds never check: their version is not a
/// published one and the dev workflow shouldn't hit GitHub.
pub(crate) fn start_background_checks(app: AppHandle) {
    if cfg!(debug_assertions) || !is_supported() {
        return;
    }
    thread::spawn(move || {
        thread::sleep(FIRST_CHECK_DELAY);
        loop {
            let _ = tauri::async_runtime::block_on(check(&app, false));
            thread::sleep(CHECK_INTERVAL);
        }
    });
}

/// Check GitHub for a newer release. Returns the update if one is available. When
/// `announce_none` is set (a manual check), "up to date" and failures are reported with
/// a notification too, so the user gets feedback either way.
pub(crate) async fn check(app: &AppHandle, announce_none: bool) -> Result<Option<UpdateInfo>, String> {
    if !is_supported() {
        return Ok(None);
    }
    let result = async {
        app.updater()
            .map_err(|error| error.to_string())?
            .check()
            .await
            .map_err(|error| error.to_string())
    }
    .await;

    let update = match result {
        Ok(update) => update,
        Err(error) => {
            log(app, DiagnosticEvent::warn(format!("Update check failed: {error}")));
            if announce_none {
                notify(app, "Update check failed", &error);
            }
            return Err(error);
        }
    };

    let Some(update) = update else {
        if announce_none {
            notify(
                app,
                "HandoffGG is up to date",
                &format!("You're running the latest version ({}).", app.package_info().version),
            );
        }
        return Ok(None);
    };

    let info = UpdateInfo::from_update(&update);
    let state = app.state::<UpdaterState>();
    let is_new = state
        .available
        .lock()
        .as_ref()
        .is_none_or(|previous| previous.version != update.version);
    *state.available.lock() = Some(update);

    if is_new || announce_none {
        log(app, DiagnosticEvent::info(format!("Update available: v{}", info.version)));
        notify(
            app,
            &format!("HandoffGG {} is available", info.version),
            "Install it from the tray menu or the settings window.",
        );
        crate::window::set_tray_update(app, Some(&info.version));
    }
    let _ = app.emit(UPDATE_AVAILABLE_EVENT, &info);
    Ok(Some(info))
}

pub(crate) fn available(app: &AppHandle) -> Option<UpdateInfo> {
    app.state::<UpdaterState>()
        .available
        .lock()
        .as_ref()
        .map(UpdateInfo::from_update)
}

/// Download and install the pending update (checking first if none is cached), then
/// restart into the new version. On Windows the MSI installer closes the app itself.
pub(crate) async fn install(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<UpdaterState>();
    {
        let mut installing = state.installing.lock();
        if *installing {
            return Err("An update is already being installed".to_string());
        }
        *installing = true;
    }

    let result = install_inner(app).await;
    if let Err(error) = &result {
        *state.installing.lock() = false;
        log(app, DiagnosticEvent::warn(format!("Update install failed: {error}")));
        notify(app, "Update failed", error);
    }
    result
}

async fn install_inner(app: &AppHandle) -> Result<(), String> {
    let cached = app.state::<UpdaterState>().available.lock().take();
    let update = match cached {
        Some(update) => update,
        None => app
            .updater()
            .map_err(|error| error.to_string())?
            .check()
            .await
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "No update is available".to_string())?,
    };

    log(app, DiagnosticEvent::info(format!("Installing update v{}", update.version)));
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|error| error.to_string())?;
    app.restart();
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    let _ = app.notification().builder().title(title).body(body).show();
}

fn log(app: &AppHandle, event: DiagnosticEvent) {
    if let Some(state) = app.try_state::<SharedState>() {
        push_event(&state, event);
    }
}
