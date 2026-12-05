//! The services of the application, built once at start-up and shared by every command.

use std::path::PathBuf;
use std::sync::Arc;

use crate::services::comments::CommentService;
use crate::services::compile::{CompileService, CompileSink};
use crate::services::files::FileService;
use crate::services::history::HistoryService;
use crate::services::identity::{IdentityService, InstitutionPolicy, load_institution_policy};
use crate::services::journal::JournalService;
use crate::services::library::LibraryService;
use crate::services::projects::{EventSink, ProjectService};
use crate::services::share::{CollabSink, ShareService};
use crate::services::spelling::SpellService;
use crate::services::store::ProjectStore;
use crate::services::templates::TemplateService;
use crate::services::trash::TrashService;
use crate::services::vault::VaultService;
use crate::session::Sessions;

/// Folders the application owns, resolved by the platform.
pub struct AppDirs {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
    /// Hunspell dictionaries shipped with the installers; missing in development builds.
    pub dictionaries: PathBuf,
}

pub struct AppState {
    pub projects: Arc<ProjectService>,
    pub files: FileService,
    pub journal: Arc<JournalService>,
    pub compile: Arc<CompileService>,
    pub spell: SpellService,
    pub history: Arc<HistoryService>,
    pub templates: TemplateService,
    pub comments: CommentService,
    pub trash: TrashService,
    pub library: LibraryService,
    pub share: Arc<ShareService>,
    pub vault: VaultService,
    pub identities: IdentityService,
    pub policy: Option<InstitutionPolicy>,
}

impl AppState {
    pub fn new(dirs: &AppDirs, sink: EventSink, compile_sink: CompileSink) -> Self {
        Self::with_collab_sink(dirs, sink, compile_sink, Arc::new(|_| {}))
    }

    pub fn with_collab_sink(
        dirs: &AppDirs,
        sink: EventSink,
        compile_sink: CompileSink,
        collab_sink: CollabSink,
    ) -> Self {
        let sessions = Arc::new(Sessions::default());
        let store = Arc::new(ProjectStore::load(dirs.config.join("projects.json")));
        let journal = Arc::new(JournalService::new(
            sessions.clone(),
            dirs.data.join("journal"),
        ));
        let history = Arc::new(HistoryService::new(
            sessions.clone(),
            dirs.cache.join("builds"),
        ));
        let share = Arc::new(ShareService::new(
            sessions.clone(),
            history.clone(),
            sink.clone(),
            collab_sink,
        ));
        let projects = Arc::new(ProjectService::new(sessions.clone(), store.clone(), sink));
        let vault = VaultService::new(
            dirs.config.join("vault.json"),
            dirs.data.join("cloud-projects"),
            projects.clone(),
            share.clone(),
        );
        let policy = load_institution_policy(None);
        let extra_template_dirs = policy
            .as_ref()
            .map(|p| p.extra_template_dirs.iter().map(PathBuf::from).collect())
            .unwrap_or_default();
        let identities = IdentityService::load(dirs.config.join("project-identities.json"));
        Self {
            compile: CompileService::new(
                sessions.clone(),
                dirs.cache.join("builds"),
                compile_sink,
                None,
            ),
            projects,
            spell: SpellService::new(
                dirs.data.join("spelling"),
                dirs.dictionaries.clone(),
                sessions.clone(),
            ),
            history,
            templates: TemplateService::with_extra_dirs(
                dirs.config.join("templates"),
                extra_template_dirs,
            ),
            comments: CommentService::new(sessions.clone()),
            trash: TrashService::load(dirs.config.join("trash.json")),
            library: LibraryService::load(dirs.config.join("library.json"), sessions.clone()),
            share,
            vault,
            identities,
            policy,
            files: FileService::new(sessions, store, journal.clone()),
            journal,
        }
    }
}
