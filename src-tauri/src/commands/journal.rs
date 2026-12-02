use tauri::State;
use tinteiro_core::paths::RelPath;

use crate::error::AppResult;
use crate::model::{JournalEntry, Revision};
use crate::state::AppState;

#[tauri::command]
pub async fn journal_write(
    state: State<'_, AppState>,
    id: String,
    rel: RelPath,
    text: String,
    base_revision: Option<Revision>,
) -> AppResult<()> {
    state
        .journal
        .write(&id, &rel, &text, base_revision.as_ref())
}

#[tauri::command]
pub async fn recover_journal(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<Vec<JournalEntry>> {
    state.journal.recover(&id)
}

/// Discards one file's entry, or all of the project's when `rel` is omitted.
#[tauri::command]
pub async fn discard_journal(
    state: State<'_, AppState>,
    id: String,
    rel: Option<RelPath>,
) -> AppResult<()> {
    state.journal.discard(&id, rel.as_ref())
}
