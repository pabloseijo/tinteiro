use tauri::State;
use tinteiro_core::history::{FileDiff, HistoryVersion};
use tinteiro_core::paths::RelPath;

use crate::error::AppResult;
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
) -> AppResult<()> {
    state.history.restore(&id, &version_id, &rel)
}
