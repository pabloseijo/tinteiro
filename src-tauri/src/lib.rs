//! The Tinteiro application: services over the pure core, exposed to the window as commands.

pub mod adapters;
pub mod commands;
pub mod engines;
pub mod error;
pub mod model;
pub mod services;
pub mod session;
pub mod state;
pub mod tree;

use std::sync::Arc;

use tauri::{Emitter, Manager};
use tauri_plugin_deep_link::DeepLinkExt;

use crate::commands::app::PendingDeepLink;

use crate::model::CompileEvent;
use crate::services::share::CollabEvent;
use crate::state::{AppDirs, AppState};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let dirs = AppDirs {
                config: app.path().app_config_dir()?,
                data: app.path().app_data_dir()?,
                cache: app.path().app_cache_dir()?,
                dictionaries: app.path().resource_dir()?.join("dictionaries"),
            };
            let window = app.handle().clone();
            let sink = Arc::new(move |event| {
                let _ = window.emit("fs:changed", event);
            });
            let window = app.handle().clone();
            let compile_sink = Arc::new(move |event| {
                let _ = match event {
                    CompileEvent::State(payload) => window.emit("compile:state", payload),
                    CompileEvent::Diagnostics(payload) => {
                        window.emit("compile:diagnostics", payload)
                    }
                    CompileEvent::Log(payload) => window.emit("compile:log", payload),
                };
            });
            let window = app.handle().clone();
            let collab_sink = Arc::new(move |event| {
                let _ = match event {
                    CollabEvent::Awareness { project, peer } => window.emit(
                        "collab:awareness",
                        serde_json::json!({ "project": project, "peer": peer }),
                    ),
                    CollabEvent::RemoteUpdate { project } => window.emit(
                        "collab:remote_update",
                        serde_json::json!({ "project": project }),
                    ),
                };
            });
            app.manage(AppState::with_collab_sink(
                &dirs,
                sink,
                compile_sink,
                collab_sink,
            ));

            let initial_link = app
                .deep_link()
                .get_current()
                .ok()
                .flatten()
                .and_then(|urls| {
                    urls.into_iter()
                        .map(|u| u.to_string())
                        .find(|u| u.starts_with("tinteiro://"))
                })
                .or_else(|| {
                    std::env::args()
                        .skip(1)
                        .find(|arg| arg.starts_with("tinteiro://"))
                });
            app.manage(PendingDeepLink(std::sync::Mutex::new(initial_link)));

            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    let raw = url.to_string();
                    if raw.starts_with("tinteiro://") {
                        if let Some(pending) = handle.try_state::<PendingDeepLink>()
                            && let Ok(mut slot) = pending.0.lock()
                        {
                            *slot = Some(raw.clone());
                        }
                        let _ = handle.emit("app:deep-link", raw);
                        if let Some(win) = handle.get_webview_window("main") {
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                        break;
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::app::take_pending_deep_link,
            commands::app::check_for_updates,
            commands::app::install_update,
            commands::projects::list_projects,
            commands::projects::open_project,
            commands::projects::close_project,
            commands::projects::forget_project,
            commands::projects::pin_project,
            commands::projects::set_main_file,
            commands::projects::get_index,
            commands::projects::list_templates,
            commands::projects::import_template,
            commands::projects::create_from_template,
            commands::projects::export_pdf,
            commands::projects::export_zip,
            commands::projects::import_zip,
            commands::projects::scan_for_projects,
            commands::projects::add_projects,
            commands::projects::archive_projects,
            commands::projects::add_project_tag,
            commands::projects::remove_project_tag,
            commands::projects::duplicate_project,
            commands::projects::export_project_zip,
            commands::projects::export_project_pdf,
            commands::projects::trash_projects,
            commands::projects::restore_projects,
            commands::projects::delete_projects_permanently,
            commands::projects::get_trash_state,
            commands::projects::set_trash_retention,
            commands::projects::restore_trashed_reference,
            commands::projects::delete_trashed_reference,
            commands::compile::compile,
            commands::compile::cancel_compile,
            commands::compile::read_output_pdf,
            commands::compile::synctex_forward,
            commands::compile::synctex_inverse,
            commands::editor::latex_folds,
            commands::editor::spell_installed,
            commands::editor::spell_import,
            commands::editor::spell_check,
            commands::editor::spell_suggest,
            commands::editor::spell_add_word,
            commands::files::read_file,
            commands::files::read_binary,
            commands::files::write_file,
            commands::files::preview_project_search,
            commands::files::apply_project_search,
            commands::files::create_file,
            commands::files::create_dir,
            commands::files::rename_entry,
            commands::files::move_entry,
            commands::files::trash_entry,
            commands::files::import_files,
            commands::files::save_binary,
            commands::journal::journal_write,
            commands::journal::recover_journal,
            commands::journal::discard_journal,
            commands::history::history_list,
            commands::history::history_snapshot,
            commands::history::history_diff,
            commands::history::history_restore,
            commands::history::history_compare,
            commands::history::history_compile_pdf,
            commands::history::history_export_zip,
            commands::history::history_set_label,
            commands::history::history_has_restore_point,
            commands::history::history_restore_project,
            commands::comments::comments_list,
            commands::comments::comments_add,
            commands::comments::comments_toggle_resolved,
            commands::comments::comments_delete,
            commands::library::library_list,
            commands::library::library_add_bibtex,
            commands::library::library_import_bibtex,
            commands::library::library_export_bibtex,
            commands::library::library_remove,
            commands::library::library_set_zotero_path,
            commands::library::library_refresh_zotero,
            commands::library::library_ensure_project_entry,
            commands::library::library_fetch_doi,
            commands::share::share_status,
            commands::share::share_create,
            commands::share::share_join,
            commands::share::share_sync,
            commands::share::share_leave,
            commands::share::share_awareness,
            commands::identity::project_identity_get,
            commands::identity::project_identity_set,
            commands::identity::project_identity_clear,
            commands::identity::policy_get,
            commands::vault::vault_status,
            commands::vault::vault_create,
            commands::vault::vault_connect,
            commands::vault::vault_publish_project,
            commands::vault::vault_pull_project,
            commands::vault::vault_disconnect,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Tinteiro");
}
