use std::path::Path;

use tauri::State;

use crate::error::AppResult;
use crate::model::ProjectSnapshot;
use crate::services::share::{CollabPeer, ShareStatus};
use crate::state::AppState;

#[tauri::command]
pub async fn share_status(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<Option<ShareStatus>> {
    let status = state.share.status(&id)?;
    if status.is_some() {
        let _ = state.share.connect_live(&id);
    }
    Ok(status)
}

#[tauri::command]
pub async fn share_create(
    state: State<'_, AppState>,
    id: String,
    server_url: String,
) -> AppResult<ShareStatus> {
    let status = tokio::task::block_in_place(|| state.share.create(&id, &server_url))?;
    let _ = state.share.connect_live(&id);
    Ok(status)
}

#[tauri::command]
pub async fn share_join(
    state: State<'_, AppState>,
    invite_url: String,
    destination: String,
) -> AppResult<ProjectSnapshot> {
    let canonical = tokio::task::block_in_place(|| {
        state.share.join_into(&invite_url, Path::new(&destination))
    })?;
    let dest_str = canonical.to_string_lossy().into_owned();
    let snapshot = state.projects.open(&dest_str)?;
    let _ = state
        .projects
        .set_origin(&snapshot.root, Some("shared".to_owned()));
    let _ = state.share.connect_live(&snapshot.id);
    Ok(snapshot)
}

#[tauri::command]
pub async fn share_sync(state: State<'_, AppState>, id: String) -> AppResult<ShareStatus> {
    tokio::task::block_in_place(|| state.share.sync(&id))
}

#[tauri::command]
pub async fn share_leave(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.share.leave(&id)
}

#[tauri::command]
pub async fn share_awareness(
    state: State<'_, AppState>,
    id: String,
    peer: CollabPeer,
) -> AppResult<()> {
    state.share.send_awareness(&id, &peer)
}
