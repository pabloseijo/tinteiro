//! The Tinteiro application: services over the pure core, exposed to the window as commands.

pub mod adapters;
pub mod commands;
pub mod error;
pub mod model;
pub mod services;
pub mod session;
pub mod state;
pub mod tree;

use std::sync::Arc;

use tauri::{Emitter, Manager};

use crate::state::{AppDirs, AppState};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dirs = AppDirs {
                config: app.path().app_config_dir()?,
                data: app.path().app_data_dir()?,
            };
            let window = app.handle().clone();
            let sink = Arc::new(move |event| {
                let _ = window.emit("fs:changed", event);
            });
            app.manage(AppState::new(&dirs, sink));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::projects::list_projects,
            commands::projects::open_project,
            commands::projects::close_project,
            commands::projects::forget_project,
            commands::projects::pin_project,
            commands::projects::set_main_file,
            commands::editor::latex_folds,
            commands::files::read_file,
            commands::files::read_binary,
            commands::files::write_file,
            commands::files::create_file,
            commands::files::create_dir,
            commands::files::rename_entry,
            commands::files::move_entry,
            commands::files::trash_entry,
            commands::journal::journal_write,
            commands::journal::recover_journal,
            commands::journal::discard_journal,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Tinteiro");
}
