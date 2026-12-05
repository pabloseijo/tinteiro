use std::io::Read;
use std::path::Path;
use std::time::Duration;

use tauri::State;
use tinteiro_core::paths::RelPath;

use crate::error::{AppError, AppResult, ErrorCode};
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

#[tauri::command]
pub async fn library_fetch_doi(doi: String) -> AppResult<String> {
    let clean = normalize_doi(&doi)
        .ok_or_else(|| AppError::new(ErrorCode::InvalidPath, "invalid DOI format"))?;
    tokio::task::spawn_blocking(move || fetch_doi_blocking(&clean))
        .await
        .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?
}

fn normalize_doi(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    for prefix in [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "http://dx.doi.org/",
        "doi:",
        "DOI:",
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.trim();
            break;
        }
    }
    if !s.starts_with("10.")
        || !s.contains('/')
        || s.len() > 256
        || s.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    Some(s.to_owned())
}

fn fetch_doi_blocking(doi: &str) -> AppResult<String> {
    const MAX_BIB_BYTES: u64 = 256 * 1024;
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout(Duration::from_secs(10))
        .build();
    let url = format!("https://doi.org/{doi}");
    let resp = agent
        .get(&url)
        .set("Accept", "application/x-bibtex; charset=utf-8")
        .set("User-Agent", "Tinteiro/0.6")
        .call()
        .map_err(|e| AppError::new(ErrorCode::Io, format!("DOI lookup failed: {e}")))?;
    let mut text = String::new();
    resp.into_reader()
        .take(MAX_BIB_BYTES)
        .read_to_string(&mut text)
        .map_err(|e| AppError::new(ErrorCode::Io, format!("failed reading BibTeX: {e}")))?;
    let trimmed = text.trim();
    if !trimmed.contains('@') {
        return Err(AppError::new(
            ErrorCode::Io,
            "DOI resolver did not return a BibTeX entry",
        ));
    }
    Ok(trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_validates_dois() {
        assert_eq!(
            normalize_doi("https://doi.org/10.1145/3290605.3300233").as_deref(),
            Some("10.1145/3290605.3300233")
        );
        assert_eq!(
            normalize_doi("  doi: 10.1000/xyz123 ").as_deref(),
            Some("10.1000/xyz123")
        );
        assert!(normalize_doi("not-a-doi").is_none());
        assert!(normalize_doi("10.1000/bad space").is_none());
    }
}
