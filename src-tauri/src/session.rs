//! An open project: its folder, its watcher and the bookkeeping that keeps the application's
//! own writes from being reported back as external changes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
use std::time::{Duration, Instant};

use tinteiro_core::paths::RelPath;
use tinteiro_core::project::is_ignored;

use crate::adapters::watcher::Watcher;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::{ChangeKind, FsChange, Revision};
use crate::tree::path_of;

/// How long after a write the application ignores the change event it caused.
pub const SELF_WRITE_WINDOW: Duration = Duration::from_millis(500);

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Session {
    pub id: String,
    /// Canonical, so comparisons with resolved paths are exact.
    pub root: PathBuf,
    /// Serialises the mutating operations of a project, so two writes never interleave.
    pub write_lock: Mutex<()>,
    own_writes: Mutex<HashMap<RelPath, (Revision, Instant)>>,
    main_file: Mutex<Option<RelPath>>,
    watcher: Mutex<Option<Watcher>>,
}

impl Session {
    pub fn new(id: String, root: PathBuf, main_file: Option<RelPath>) -> Self {
        Self {
            id,
            root,
            write_lock: Mutex::new(()),
            own_writes: Mutex::new(HashMap::new()),
            main_file: Mutex::new(main_file),
            watcher: Mutex::new(None),
        }
    }

    pub fn attach_watcher(&self, watcher: Watcher) {
        *lock(&self.watcher) = Some(watcher);
    }

    pub fn main_file(&self) -> Option<RelPath> {
        lock(&self.main_file).clone()
    }

    pub fn set_main_file(&self, main_file: Option<RelPath>) {
        *lock(&self.main_file) = main_file;
    }

    /// Resolves a path that must already exist. Anything that ends up outside the project,
    /// including through a link, is refused.
    pub fn resolve_existing(&self, rel: &RelPath) -> AppResult<PathBuf> {
        let resolved = dunce::canonicalize(path_of(&self.root, rel))?;
        self.ensure_inside(&resolved)?;
        Ok(resolved)
    }

    /// Resolves the entry itself, which may not exist yet: the parent folder is resolved and
    /// checked, the name is appended. A link at the end is not followed, so renaming or
    /// trashing a link acts on the link.
    pub fn resolve_entry(&self, rel: &RelPath) -> AppResult<PathBuf> {
        let parent = match rel.parent() {
            Some(parent) => self.resolve_existing(&parent)?,
            None => self.root.clone(),
        };
        Ok(parent.join(rel.file_name()))
    }

    fn ensure_inside(&self, path: &Path) -> AppResult<()> {
        if path.starts_with(&self.root) {
            Ok(())
        } else {
            Err(AppError::new(
                ErrorCode::OutsideProject,
                format!("`{}` resolves outside the project folder", path.display()),
            ))
        }
    }

    pub fn note_own_write(&self, rel: &RelPath, revision: Revision) {
        let mut writes = lock(&self.own_writes);
        writes.retain(|_, (_, at)| at.elapsed() < SELF_WRITE_WINDOW);
        writes.insert(rel.clone(), (revision, Instant::now()));
    }

    /// True when the file on disk is exactly what the application wrote moments ago. A change
    /// by someone else inside the window has another revision and is still reported.
    fn is_own_write(&self, rel: &RelPath, current: &Revision) -> bool {
        lock(&self.own_writes)
            .get(rel)
            .is_some_and(|(written, at)| at.elapsed() < SELF_WRITE_WINDOW && written == current)
    }

    /// Turns the raw paths of one debounced batch into the changes worth reporting.
    pub fn changes_from(&self, paths: &[PathBuf]) -> Vec<FsChange> {
        let mut changes: Vec<FsChange> = Vec::new();
        for path in paths {
            let Ok(relative) = path.strip_prefix(&self.root) else {
                continue;
            };
            let Ok(rel) = RelPath::new(&relative.to_string_lossy()) else {
                continue;
            };
            if is_ignored(&rel) {
                continue;
            }
            let kind = match std::fs::metadata(path) {
                Ok(metadata) if self.is_own_write(&rel, &Revision::of(&metadata)) => continue,
                Ok(_) => ChangeKind::Changed,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => ChangeKind::Removed,
                // Locked or unreadable for a moment: the file is still there.
                Err(_) => ChangeKind::Changed,
            };
            if !changes.iter().any(|change| change.rel == rel) {
                changes.push(FsChange { rel, kind });
            }
        }
        // A folder is reported as touched whenever something inside it changes. The inner
        // change is the useful one, so a folder is kept only when nothing below it is listed.
        let listed: Vec<RelPath> = changes.iter().map(|change| change.rel.clone()).collect();
        changes.retain(|change| {
            let prefix = format!("{}/", change.rel);
            !listed
                .iter()
                .any(|other| other.as_str().starts_with(&prefix))
        });
        changes
    }
}

#[derive(Default)]
pub struct Sessions(RwLock<HashMap<String, Arc<Session>>>);

impl Sessions {
    pub fn get(&self, id: &str) -> AppResult<Arc<Session>> {
        self.find(id).ok_or_else(|| {
            AppError::new(ErrorCode::UnknownProject, format!("no open project `{id}`"))
        })
    }

    pub fn find(&self, id: &str) -> Option<Arc<Session>> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .cloned()
    }

    pub fn insert(&self, session: Arc<Session>) {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(session.id.clone(), session);
    }

    pub fn remove(&self, id: &str) {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
    }
}
