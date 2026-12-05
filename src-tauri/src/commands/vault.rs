use tauri::State;

use crate::error::AppResult;
use crate::model::ProjectSnapshot;
use crate::services::vault::VaultStatus;
use crate::state::AppState;

#[tauri::command]
pub async fn vault_status(state: State<'_, AppState>) -> AppResult<Option<VaultStatus>> {
    tokio::task::block_in_place(|| state.vault.status())
}

#[tauri::command]
pub async fn vault_create(
    state: State<'_, AppState>,
    server_url: String,
    sync_root: Option<String>,
) -> AppResult<VaultStatus> {
    tokio::task::block_in_place(|| state.vault.create(&server_url, sync_root.as_deref()))
}

#[tauri::command]
pub async fn vault_connect(
    state: State<'_, AppState>,
    sync_link: String,
    sync_root: Option<String>,
) -> AppResult<VaultStatus> {
    tokio::task::block_in_place(|| state.vault.connect(&sync_link, sync_root.as_deref()))
}

#[tauri::command]
pub async fn vault_publish_project(
    state: State<'_, AppState>,
    project_path: String,
) -> AppResult<VaultStatus> {
    tokio::task::block_in_place(|| state.vault.publish_project(&project_path))
}

#[tauri::command]
pub async fn vault_pull_project(
    state: State<'_, AppState>,
    room_id: String,
) -> AppResult<ProjectSnapshot> {
    let path = tokio::task::block_in_place(|| state.vault.pull_project(&room_id))?;
    let path_str = path.to_string_lossy().into_owned();
    let snapshot = state.projects.open(&path_str)?;
    let _ = state
        .projects
        .set_origin(&snapshot.root, Some("shared".to_owned()));
    let _ = state.share.connect_live(&snapshot.id);
    Ok(snapshot)
}

#[tauri::command]
pub async fn vault_disconnect(state: State<'_, AppState>) -> AppResult<()> {
    state.vault.disconnect()
}
