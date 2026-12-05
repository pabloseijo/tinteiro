use tauri::State;
use tauri::ipc::Response;
use tinteiro_core::paths::RelPath;

use crate::error::AppResult;
use crate::model::{FileContent, Revision, TreeEntry};
use crate::services::search::{SearchPreview, SearchQuery};
use crate::state::AppState;

#[tauri::command]
pub async fn read_file(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
) -> AppResult<FileContent> {
    state.files.read(&id, &rel)
}

#[tauri::command]
pub async fn read_binary(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
) -> AppResult<Response> {
    state.files.read_binary(&id, &rel).map(Response::new)
}

#[tauri::command]
pub async fn write_file(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
    text: String,
    expected_revision: Revision,
) -> AppResult<Revision> {
    state.files.write(&id, &rel, &text, &expected_revision)
}

#[tauri::command]
pub async fn preview_project_search(
    state: State<'_, AppState>,
    id: String,
    query: SearchQuery,
) -> AppResult<SearchPreview> {
    state.files.preview_search(&id, &query)
}

#[tauri::command]
pub async fn apply_project_search(
    state: State<'_, AppState>,
    id: String,
    preview: Option<u32>,
    protected: Vec<RelPath>,
) -> AppResult<Vec<RelPath>> {
    state.files.apply_search(&id, preview, &protected)
}

#[tauri::command]
pub async fn create_file(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
) -> AppResult<TreeEntry> {
    state.files.create_file(&id, &rel)
}

#[tauri::command]
pub async fn create_dir(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
) -> AppResult<TreeEntry> {
    state.files.create_dir(&id, &rel)
}

#[tauri::command]
pub async fn rename_entry(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
    new_name: String,
) -> AppResult<TreeEntry> {
    state.files.rename(&id, &rel, &new_name)
}

#[tauri::command]
pub async fn move_entry(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
    new_parent: Option<RelPath>,
) -> AppResult<TreeEntry> {
    state.files.move_entry(&id, &rel, new_parent.as_ref())
}

#[tauri::command]
pub async fn trash_entry(state: State<'_, AppState>, id: String, rel: RelPath) -> AppResult<()> {
    state.files.trash(&id, &rel)
}

#[tauri::command]
pub async fn import_files(
    state: State<'_, AppState>,
    id: String,
    folder: Option<RelPath>,
    sources: Vec<std::path::PathBuf>,
) -> AppResult<Vec<TreeEntry>> {
    state.files.import_files(&id, folder.as_ref(), &sources)
}

#[tauri::command]
pub async fn save_binary(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
    bytes: Vec<u8>,
) -> AppResult<TreeEntry> {
    state.files.save_binary(&id, &rel, &bytes)
}
