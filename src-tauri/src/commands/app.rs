use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};
use tinteiro_core::info::AppInfo;
use ts_rs::TS;

use crate::error::{AppError, AppResult, ErrorCode};

#[derive(Default)]
pub struct PendingDeepLink(pub Mutex<Option<String>>);

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct UpdateCheck {
    pub current: String,
    pub latest: String,
    pub update_available: bool,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo::current()
}

#[tauri::command]
pub fn take_pending_deep_link(pending: State<'_, PendingDeepLink>) -> Option<String> {
    pending.0.lock().ok().and_then(|mut slot| slot.take())
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) -> AppResult<UpdateCheck> {
    let current = AppInfo::current().version;
    let update = find_update(&app).await?;
    Ok(UpdateCheck {
        update_available: update.is_some(),
        latest: update.map_or_else(|| current.clone(), |update| update.version),
        current,
    })
}

/// Downloads the new version, checks its signature, installs it and restarts.
/// On Windows the installer closes the app and reopens it itself.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> AppResult<()> {
    let Some(update) = find_update(&app).await? else {
        return Ok(());
    };
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(update_error)?;
    app.restart()
}

/// The release newer than this one, from the `latest.json` of the latest GitHub release.
async fn find_update(app: &AppHandle) -> AppResult<Option<Update>> {
    app.updater()
        .map_err(update_error)?
        .check()
        .await
        .map_err(update_error)
}

fn update_error(error: tauri_plugin_updater::Error) -> AppError {
    AppError::new(ErrorCode::Io, format!("update failed: {error}"))
}
