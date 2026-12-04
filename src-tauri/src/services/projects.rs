//! Opening and closing projects, and the list of projects the user has opened.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use tinteiro_core::index::ProjectIndex;
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::{FileKind, classify, find_root_documents};

use super::index::IndexDraft;
use super::store::ProjectStore;
use super::{now_seconds, short_hash};
use crate::adapters::watcher;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::{FsChanged, ProjectSnapshot, ProjectSummary};
use crate::session::{Session, Sessions, lock};
use crate::tree;

/// Where change events go. The application sends them to the window; tests collect them.
pub type EventSink = Arc<dyn Fn(FsChanged) + Send + Sync>;

/// Files larger than this are not searched for `\documentclass`; a root document is small.
const MAX_ROOT_CANDIDATE_BYTES: u64 = 1 << 20;

pub struct ProjectService {
    sessions: Arc<Sessions>,
    store: Arc<ProjectStore>,
    sink: EventSink,
}

impl ProjectService {
    pub fn new(sessions: Arc<Sessions>, store: Arc<ProjectStore>, sink: EventSink) -> Self {
        Self {
            sessions,
            store,
            sink,
        }
    }

    /// Pinned projects first, then the most recently opened.
    pub fn list(&self) -> Vec<ProjectSummary> {
        let mut summaries: Vec<ProjectSummary> = self
            .store
            .all()
            .into_iter()
            .map(|stored| ProjectSummary {
                name: folder_name(Path::new(&stored.path)),
                main_file: stored
                    .main_file
                    .as_deref()
                    .and_then(|m| RelPath::new(m).ok()),
                exists: Path::new(&stored.path).is_dir(),
                path: stored.path,
                pinned: stored.pinned,
                last_opened: stored.last_opened,
            })
            .collect();
        summaries.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.last_opened.cmp(&a.last_opened))
        });
        summaries
    }

    pub fn open(&self, path: &str) -> AppResult<ProjectSnapshot> {
        let root = dunce::canonicalize(path)?;
        if !root.is_dir() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                format!("`{}` is not a folder", root.display()),
            ));
        }
        let key = root.to_string_lossy().into_owned();
        let id = short_hash(&key);
        let entries = tree::list(&root)?;

        let session = match self.sessions.find(&id) {
            Some(session) => session,
            None => {
                let main_file = self
                    .remembered_main(&key, &root)
                    .or_else(|| detect_main(&root, &entries));
                let session = Arc::new(Session::new(id.clone(), root.clone(), main_file));
                self.watch(&session)?;
                self.sessions.insert(session.clone());
                session
            }
        };

        let main_file = session.main_file();
        self.store.update(&key, |stored| {
            stored.last_opened = now_seconds();
            stored.main_file = main_file.as_ref().map(|main| main.as_str().to_owned());
        })?;
        Ok(ProjectSnapshot {
            id,
            name: folder_name(&root),
            root: key,
            main_file,
            tree: entries,
        })
    }

    pub fn close(&self, id: &str) {
        self.sessions.remove(id);
    }

    pub fn root(&self, id: &str) -> AppResult<std::path::PathBuf> {
        Ok(self.sessions.get(id)?.root.clone())
    }

    pub fn get_index(
        &self,
        id: &str,
        files: Vec<RelPath>,
        drafts: Vec<IndexDraft>,
    ) -> AppResult<ProjectIndex> {
        let session = self.sessions.get(id)?;
        let result = lock(&session.index).get(&session, files, drafts);
        Ok(result)
    }

    pub fn forget(&self, path: &str) -> AppResult<()> {
        self.store.remove(path)
    }

    pub fn pin(&self, path: &str, pinned: bool) -> AppResult<()> {
        self.store.update(path, |stored| stored.pinned = pinned)
    }

    pub fn set_main_file(&self, id: &str, rel: &RelPath) -> AppResult<()> {
        let session = self.sessions.get(id)?;
        let resolved = session.resolve_existing(rel)?;
        if !resolved.is_file() || classify(rel) != FileKind::Tex {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                format!("`{rel}` is not a .tex file"),
            ));
        }
        session.set_main_file(Some(rel.clone()));
        let key = session.root.to_string_lossy().into_owned();
        self.store.update(&key, |stored| {
            stored.main_file = Some(rel.as_str().to_owned())
        })
    }

    fn remembered_main(&self, key: &str, root: &Path) -> Option<RelPath> {
        let rel = RelPath::new(self.store.get(key)?.main_file.as_deref()?).ok()?;
        tree::path_of(root, &rel).is_file().then_some(rel)
    }

    fn watch(&self, session: &Arc<Session>) -> AppResult<()> {
        let weak = Arc::downgrade(session);
        let sink = self.sink.clone();
        let project = session.id.clone();
        let handle = watcher::watch(&session.root, move |paths| {
            let Some(session) = weak.upgrade() else {
                return;
            };
            let changes = session.changes_from(&paths);
            if !changes.is_empty() {
                {
                    let mut index = lock(&session.index);
                    for change in &changes {
                        index.invalidate(&change.rel);
                    }
                }
                sink(FsChanged {
                    project: project.clone(),
                    changes,
                });
            }
        })
        .map_err(std::io::Error::other)?;
        session.attach_watcher(handle);
        Ok(())
    }
}

fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

fn detect_main(root: &Path, entries: &[crate::model::TreeEntry]) -> Option<RelPath> {
    let sources: Vec<(RelPath, String)> = tree::files(entries)
        .into_iter()
        .filter(|rel| classify(rel) == FileKind::Tex)
        .filter_map(|rel| {
            let path = tree::path_of(root, &rel);
            if fs::metadata(&path).ok()?.len() > MAX_ROOT_CANDIDATE_BYTES {
                return None;
            }
            let text = String::from_utf8_lossy(&fs::read(path).ok()?).into_owned();
            Some((rel, text))
        })
        .collect();
    let borrowed: Vec<(RelPath, &str)> = sources
        .iter()
        .map(|(rel, text)| (rel.clone(), text.as_str()))
        .collect();
    find_root_documents(&borrowed).into_iter().next()
}
