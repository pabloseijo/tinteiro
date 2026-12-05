use std::path::Path;

use tauri::State;
use tinteiro_core::paths::RelPath;

use crate::error::AppResult;
use crate::services::library::{LibraryReference, LibraryState};
use crate::state::AppState;

#[tauri::command]
pub async fn library_list(state: State<'_, AppState>) -> AppResult<LibraryState> {
    Ok(state.library.list())
}

#[tauri::command]
pub async fn library_add_bibtex(
    state: State<'_, AppState>,
    bibtex: String,
) -> AppResult<Vec<LibraryReference>> {
    state.library.add_bibtex(&bibtex, None)
}

#[tauri::command]
pub async fn library_import_bibtex(
    state: State<'_, AppState>,
    path: String,
) -> AppResult<Vec<LibraryReference>> {
    state.library.import_bibtex_file(Path::new(&path))
}

#[tauri::command]
pub async fn library_export_bibtex(
    state: State<'_, AppState>,
    destination: String,
) -> AppResult<()> {
    state.library.export_bibtex_file(Path::new(&destination))
}

#[tauri::command]
pub async fn library_remove(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.library.remove_to_trash(&id, &state.trash)
}

#[tauri::command]
pub async fn library_set_zotero_path(
    state: State<'_, AppState>,
    path: Option<String>,
) -> AppResult<LibraryState> {
    state.library.set_zotero_export_path(path)
}

#[tauri::command]
pub async fn library_refresh_zotero(state: State<'_, AppState>) -> AppResult<LibraryState> {
    state.library.refresh_zotero()
}

#[tauri::command]
pub async fn library_ensure_project_entry(
    state: State<'_, AppState>,
    project_id: String,
    bib_rel: RelPath,
    reference_id: String,
) -> AppResult<String> {
    state
        .library
        .ensure_project_entry(&project_id, &bib_rel, &reference_id)
}
