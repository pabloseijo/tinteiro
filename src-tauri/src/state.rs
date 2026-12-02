//! The services of the application, built once at start-up and shared by every command.

use std::path::PathBuf;
use std::sync::Arc;

use crate::services::files::FileService;
use crate::services::journal::JournalService;
use crate::services::projects::{EventSink, ProjectService};
use crate::services::store::ProjectStore;
use crate::session::Sessions;

/// Folders the application owns, resolved by the platform.
pub struct AppDirs {
    pub config: PathBuf,
    pub data: PathBuf,
}

pub struct AppState {
    pub projects: ProjectService,
    pub files: FileService,
    pub journal: Arc<JournalService>,
}

impl AppState {
    pub fn new(dirs: &AppDirs, sink: EventSink) -> Self {
        let sessions = Arc::new(Sessions::default());
        let store = Arc::new(ProjectStore::load(dirs.config.join("projects.json")));
        let journal = Arc::new(JournalService::new(
            sessions.clone(),
            dirs.data.join("journal"),
        ));
        Self {
            projects: ProjectService::new(sessions.clone(), store.clone(), sink),
            files: FileService::new(sessions, store, journal.clone()),
            journal,
        }
    }
}
