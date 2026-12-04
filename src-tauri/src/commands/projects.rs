use tauri::State;
use tinteiro_core::index::ProjectIndex;
use tinteiro_core::paths::RelPath;

use crate::error::AppResult;
use crate::model::{ProjectSnapshot, ProjectSummary};
use crate::services::index::IndexDraft;
use crate::state::AppState;

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> AppResult<Vec<ProjectSummary>> {
    Ok(state.projects.list())
}

#[tauri::command]
pub async fn open_project(state: State<'_, AppState>, path: String) -> AppResult<ProjectSnapshot> {
    state.projects.open(&path)
}

#[tauri::command]
pub async fn close_project(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.compile.close(&id);
    state.projects.close(&id);
    Ok(())
}

#[tauri::command]
pub async fn forget_project(state: State<'_, AppState>, path: String) -> AppResult<()> {
    state.projects.forget(&path)
}

#[tauri::command]
pub async fn pin_project(state: State<'_, AppState>, path: String, pinned: bool) -> AppResult<()> {
    state.projects.pin(&path, pinned)
}

#[tauri::command]
pub async fn set_main_file(state: State<'_, AppState>, id: String, rel: RelPath) -> AppResult<()> {
    state.projects.set_main_file(&id, &rel)
}

#[tauri::command]
pub async fn get_index(
    state: State<'_, AppState>,
    id: String,
    files: Vec<RelPath>,
    drafts: Vec<IndexDraft>,
) -> AppResult<ProjectIndex> {
    state.projects.get_index(&id, files, drafts)
}
