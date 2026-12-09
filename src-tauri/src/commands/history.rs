use std::path::Path;

use tauri::State;
use tauri::ipc::Response;
use tinteiro_core::history::{FileDiff, HistoryVersion};
use tinteiro_core::paths::RelPath;

use crate::error::{AppError, AppResult, ErrorCode};
use crate::state::AppState;

#[tauri::command]
pub async fn history_list(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<Vec<HistoryVersion>> {
    state.history.list(&id)
}

#[tauri::command]
pub async fn history_snapshot(
    state: State<'_, AppState>,
    id: String,
    summary: String,
) -> AppResult<Option<HistoryVersion>> {
    state.history.snapshot(&id, &summary)
}

#[tauri::command]
pub async fn history_diff(
    state: State<'_, AppState>,
    id: String,
    version_id: String,
) -> AppResult<Vec<FileDiff>> {
    state.history.diff(&id, &version_id)
}

#[tauri::command]
pub async fn history_restore(
    state: State<'_, AppState>,
    id: String,
    version_id: String,
    rel: RelPath,
    only_missing: Option<bool>,
) -> AppResult<()> {
    if only_missing.unwrap_or(false) {
        state.history.recover(&id, &version_id, &rel)
    } else {
        state.history.restore(&id, &version_id, &rel)
    }
}

#[tauri::command]
pub async fn history_compare(
    state: State<'_, AppState>,
    id: String,
    from_version: String,
    to_version: Option<String>,
) -> AppResult<Vec<FileDiff>> {
    state
        .history
        .compare(&id, &from_version, to_version.as_deref())
}

#[tauri::command]
pub async fn history_compile_pdf(
    state: State<'_, AppState>,
    id: String,
    version_id: String,
) -> AppResult<Response> {
    state
        .history
        .compile_pdf(&id, &version_id)
        .map(Response::new)
}

#[tauri::command]
pub async fn history_export_zip(
    state: State<'_, AppState>,
    id: String,
    version_id: String,
    destination: String,
) -> AppResult<()> {
    let history = state.history.clone();
    tokio::task::spawn_blocking(move || {
        history.export_zip(&id, &version_id, Path::new(&destination))
    })
    .await
    .map_err(|error| AppError::new(ErrorCode::Io, error.to_string()))?
}

#[tauri::command]
pub async fn history_set_label(
    state: State<'_, AppState>,
    id: String,
    version_id: String,
    label: String,
    add: bool,
) -> AppResult<()> {
    state.history.set_label(&id, &version_id, &label, add)
}
