use tauri::State;
use tinteiro_core::comments::Comment;
use tinteiro_core::paths::RelPath;

use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub async fn comments_list(state: State<'_, AppState>, id: String) -> AppResult<Vec<Comment>> {
    state.comments.list(&id)
}

#[tauri::command]
pub async fn comments_add(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
    line: u32,
    body: String,
    author: Option<String>,
) -> AppResult<Comment> {
    state.comments.add(&id, &rel, line, &body, author)
}

#[tauri::command]
pub async fn comments_toggle_resolved(
    state: State<'_, AppState>,
    id: String,
    comment_id: String,
) -> AppResult<()> {
    state.comments.toggle_resolved(&id, &comment_id)
}

#[tauri::command]
pub async fn comments_delete(
    state: State<'_, AppState>,
    id: String,
    comment_id: String,
) -> AppResult<()> {
    state.comments.delete(&id, &comment_id)
}
