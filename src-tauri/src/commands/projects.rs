use std::path::Path;

use tauri::State;
use tinteiro_core::index::ProjectIndex;
use tinteiro_core::paths::RelPath;

use crate::error::AppResult;
use crate::model::{ProjectSnapshot, ProjectSummary};
use crate::services::archive;
use crate::services::index::IndexDraft;
use crate::services::now_seconds;
use crate::services::templates::TemplateInfo;
use crate::services::trash::{TrashState, TrashedReference};
use crate::state::AppState;

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> AppResult<Vec<ProjectSummary>> {
    let retention = state.trash.get().retention_days;
    let _ = state.projects.purge_expired_trash(retention, now_seconds());
    Ok(state.projects.list())
}

#[tauri::command]
pub async fn open_project(state: State<'_, AppState>, path: String) -> AppResult<ProjectSnapshot> {
    state.projects.open(&path)
}

#[tauri::command]
pub async fn close_project(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.share.disconnect_live(&id);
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

#[tauri::command]
pub async fn list_templates(state: State<'_, AppState>) -> AppResult<Vec<TemplateInfo>> {
    Ok(state.templates.list())
}

#[tauri::command]
pub async fn import_template(
    state: State<'_, AppState>,
    source: String,
    name: String,
) -> AppResult<TemplateInfo> {
    state.templates.import_local(Path::new(&source), &name)
}

#[tauri::command]
pub async fn create_from_template(
    state: State<'_, AppState>,
    template_id: String,
    destination: String,
) -> AppResult<ProjectSnapshot> {
    let author = state.identities.last_display_name();
    state.templates.populate_with_author(
        &template_id,
        Path::new(&destination),
        author.as_deref(),
    )?;
    state.projects.open(&destination)
}

#[tauri::command]
pub async fn export_pdf(
    state: State<'_, AppState>,
    id: String,
    compile: u32,
    destination: String,
) -> AppResult<()> {
    let bytes = state.compile.read_pdf(&id, compile)?;
    archive::export_bytes(Path::new(&destination), &bytes)
}

#[tauri::command]
pub async fn export_outputs(
    state: State<'_, AppState>,
    id: String,
    compile: u32,
    destination: String,
) -> AppResult<()> {
    state
        .compile
        .export_outputs(&id, compile, Path::new(&destination))
}

#[tauri::command]
pub async fn export_zip(
    state: State<'_, AppState>,
    id: String,
    destination: String,
) -> AppResult<()> {
    let root = state.projects.root(&id)?;
    archive::export_zip(&root, Path::new(&destination))
}

#[tauri::command]
pub async fn import_zip(
    state: State<'_, AppState>,
    zip_path: String,
    destination: String,
) -> AppResult<ProjectSnapshot> {
    archive::import_zip(Path::new(&zip_path), Path::new(&destination))?;
    let snapshot = state.projects.open(&destination)?;
    let _ = state
        .projects
        .set_origin(&snapshot.root, Some("imported".to_owned()));
    Ok(snapshot)
}

#[tauri::command]
pub async fn scan_for_projects(
    state: State<'_, AppState>,
    root: String,
    max_depth: Option<usize>,
) -> AppResult<Vec<ProjectSummary>> {
    state
        .projects
        .scan_for_projects(Path::new(&root), max_depth.unwrap_or(4))
}

#[tauri::command]
pub async fn add_projects(state: State<'_, AppState>, paths: Vec<String>) -> AppResult<()> {
    state.projects.add_projects(&paths)
}

#[tauri::command]
pub async fn archive_projects(
    state: State<'_, AppState>,
    paths: Vec<String>,
    archived: bool,
) -> AppResult<()> {
    state.projects.set_archived(&paths, archived)
}

#[tauri::command]
pub async fn add_project_tag(
    state: State<'_, AppState>,
    paths: Vec<String>,
    tag: String,
) -> AppResult<()> {
    state.projects.add_tag(&paths, &tag)
}

#[tauri::command]
pub async fn remove_project_tag(
    state: State<'_, AppState>,
    path: String,
    tag: String,
) -> AppResult<()> {
    state.projects.remove_tag(&path, &tag)
}

#[tauri::command]
pub async fn duplicate_project(
    state: State<'_, AppState>,
    path: String,
    destination: String,
) -> AppResult<ProjectSummary> {
    state.projects.duplicate(&path, Path::new(&destination))
}

#[tauri::command]
pub async fn export_project_zip(
    state: State<'_, AppState>,
    path: String,
    destination: String,
) -> AppResult<()> {
    state
        .projects
        .export_project_zip(&path, Path::new(&destination))
}

#[tauri::command]
pub async fn export_project_pdf(
    state: State<'_, AppState>,
    path: String,
    destination: String,
) -> AppResult<()> {
    state
        .projects
        .export_project_pdf(&path, Path::new(&destination))
}

#[tauri::command]
pub async fn trash_projects(state: State<'_, AppState>, paths: Vec<String>) -> AppResult<()> {
    state.projects.trash_projects(&paths)
}

#[tauri::command]
pub async fn restore_projects(state: State<'_, AppState>, paths: Vec<String>) -> AppResult<()> {
    state.projects.restore_projects(&paths)
}

#[tauri::command]
pub async fn delete_projects_permanently(
    state: State<'_, AppState>,
    paths: Vec<String>,
    delete_folders: bool,
) -> AppResult<()> {
    state
        .projects
        .delete_projects_permanently(&paths, delete_folders)
}

#[tauri::command]
pub async fn get_trash_state(state: State<'_, AppState>) -> AppResult<TrashState> {
    let _ = state.trash.purge_expired();
    Ok(state.trash.get())
}

#[tauri::command]
pub async fn set_trash_retention(
    state: State<'_, AppState>,
    days: Option<u32>,
) -> AppResult<TrashState> {
    let updated = state.trash.set_retention(days)?;
    let _ = state
        .projects
        .purge_expired_trash(updated.retention_days, now_seconds());
    let _ = state.trash.purge_expired();
    Ok(state.trash.get())
}

#[tauri::command]
pub async fn restore_trashed_reference(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<Option<TrashedReference>> {
    let restored = state.trash.restore_reference(&id)?;
    if let Some(ref item) = restored {
        state.library.restore_trashed(item.clone())?;
    }
    Ok(restored)
}

#[tauri::command]
pub async fn delete_trashed_reference(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.trash.delete_reference(&id)
}
