//! Opening and closing projects, and the list of projects the user has opened.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use tinteiro_core::index::ProjectIndex;
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::{FileKind, classify, find_root_documents, has_documentclass};

use super::archive;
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
const MAX_SCAN_DEPTH: usize = 12;
const MAX_SCAN_RESULTS: usize = 200;
const SKIP_DIRS: &[&str] = &["node_modules", "target", "build", "dist", "__pycache__"];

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
            .map(|stored| {
                let root = Path::new(&stored.path);
                let main_file = stored
                    .main_file
                    .as_deref()
                    .and_then(|m| RelPath::new(m).ok());
                let exists = root.is_dir();
                let last_modified = if exists {
                    project_mtime(root, main_file.as_ref())
                } else {
                    0
                };
                ProjectSummary {
                    name: folder_name(root),
                    main_file,
                    exists,
                    path: stored.path,
                    pinned: stored.pinned,
                    archived: stored.archived,
                    tags: stored.tags,
                    origin: stored.origin,
                    last_opened: stored.last_opened,
                    last_modified,
                    trashed_at: stored.trashed_at,
                }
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
            Some(session) => {
                if session
                    .main_file()
                    .is_none_or(|main| !tree::path_of(&root, &main).is_file())
                {
                    session.set_main_file(detect_main(&root, &entries));
                }
                session
            }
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
            stored.trashed_at = None;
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
        self.store.remove(path)?;
        Ok(())
    }

    /// Moves project records to Tinteiro's Trash without deleting external folders on disk.
    pub fn trash_projects(&self, paths: &[String]) -> AppResult<()> {
        let now = now_seconds();
        for path in paths {
            self.store
                .update(path, |stored| stored.trashed_at = Some(now))?;
        }
        Ok(())
    }

    pub fn restore_projects(&self, paths: &[String]) -> AppResult<()> {
        for path in paths {
            self.store.update(path, |stored| stored.trashed_at = None)?;
        }
        Ok(())
    }

    /// Permanently removes project records from Tinteiro. Only when `delete_folders` is true
    /// are the external project folders on disk also removed.
    pub fn delete_projects_permanently(
        &self,
        paths: &[String],
        delete_folders: bool,
    ) -> AppResult<()> {
        for path in paths {
            let removed = self.store.remove(path)?;
            if delete_folders && removed.is_some() {
                let target = Path::new(path);
                if let Ok(meta) = fs::symlink_metadata(target)
                    && !meta.file_type().is_symlink()
                    && meta.is_dir()
                {
                    fs::remove_dir_all(target)?;
                }
            }
        }
        Ok(())
    }

    /// Removes expired trashed project records when retention is enabled.
    /// Never deletes external project folders on disk.
    pub fn purge_expired_trash(&self, retention_days: Option<u32>, now: u64) -> AppResult<usize> {
        let Some(days) = retention_days.filter(|&d| d > 0) else {
            return Ok(0);
        };
        let cutoff = now.saturating_sub(u64::from(days) * 86_400);
        let expired: Vec<String> = self
            .store
            .all()
            .into_iter()
            .filter(|p| p.trashed_at.is_some_and(|ts| ts <= cutoff))
            .map(|p| p.path)
            .collect();
        let count = expired.len();
        for path in expired {
            self.store.remove(&path)?;
        }
        Ok(count)
    }

    pub fn pin(&self, path: &str, pinned: bool) -> AppResult<()> {
        self.store.update(path, |stored| stored.pinned = pinned)
    }

    pub fn set_archived(&self, paths: &[String], archived: bool) -> AppResult<()> {
        for path in paths {
            self.store
                .update(path, |stored| stored.archived = archived)?;
        }
        Ok(())
    }

    pub fn add_tag(&self, paths: &[String], tag: &str) -> AppResult<()> {
        let clean = tag.trim();
        if clean.is_empty() {
            return Ok(());
        }
        for path in paths {
            self.store.update(path, |stored| {
                if !stored.tags.iter().any(|t| t.eq_ignore_ascii_case(clean)) {
                    stored.tags.push(clean.to_owned());
                    stored.tags.sort_by_key(|t| t.to_lowercase());
                }
            })?;
        }
        Ok(())
    }

    pub fn remove_tag(&self, path: &str, tag: &str) -> AppResult<()> {
        self.store.update(path, |stored| {
            stored.tags.retain(|t| !t.eq_ignore_ascii_case(tag));
        })
    }

    pub fn set_origin(&self, path: &str, origin: Option<String>) -> AppResult<()> {
        self.store.update(path, |stored| stored.origin = origin)
    }

    /// Copies a project folder into a new or empty destination and registers it in the store.
    pub fn duplicate(&self, source_path: &str, destination: &Path) -> AppResult<ProjectSummary> {
        let source = dunce::canonicalize(source_path)?;
        if !source.is_dir() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                format!("`{}` is not a folder", source.display()),
            ));
        }
        if destination.exists() {
            if !destination.is_dir() {
                return Err(AppError::new(
                    ErrorCode::AlreadyExists,
                    "destination path is not a folder",
                ));
            }
            if fs::read_dir(destination)?.next().is_some() {
                return Err(AppError::new(
                    ErrorCode::AlreadyExists,
                    "destination folder must be empty",
                ));
            }
        } else {
            fs::create_dir_all(destination)?;
        }
        let canonical_dest = dunce::canonicalize(destination)?;
        if canonical_dest.starts_with(&source) {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "cannot duplicate a project inside itself",
            ));
        }
        copy_dir_contents(&source, &canonical_dest)?;

        let key = canonical_dest.to_string_lossy().into_owned();
        let source_key = source.to_string_lossy().into_owned();
        let existing = self.store.get(&source_key);
        let main_file = existing
            .as_ref()
            .and_then(|s| s.main_file.as_deref())
            .and_then(|m| RelPath::new(m).ok())
            .or_else(|| detect_direct_root_tex(&canonical_dest));
        let tags = existing.map(|s| s.tags).unwrap_or_default();
        let now = now_seconds();
        self.store.update(&key, |stored| {
            stored.main_file = main_file.as_ref().map(|m| m.as_str().to_owned());
            stored.tags = tags.clone();
            stored.last_opened = now;
        })?;
        Ok(ProjectSummary {
            name: folder_name(&canonical_dest),
            path: key,
            main_file: main_file.clone(),
            pinned: false,
            archived: false,
            tags,
            origin: None,
            last_opened: now,
            last_modified: project_mtime(&canonical_dest, main_file.as_ref()),
            trashed_at: None,
            exists: true,
        })
    }

    pub fn export_project_zip(&self, path: &str, destination: &Path) -> AppResult<()> {
        let root = dunce::canonicalize(path)?;
        if !root.is_dir() {
            return Err(AppError::new(
                ErrorCode::NotFound,
                format!("`{}` is not a folder", root.display()),
            ));
        }
        archive::export_zip(&root, destination)
    }

    pub fn export_project_pdf(&self, path: &str, destination: &Path) -> AppResult<()> {
        let root = dunce::canonicalize(path)?;
        if !root.is_dir() {
            return Err(AppError::new(
                ErrorCode::NotFound,
                format!("`{}` is not a folder", root.display()),
            ));
        }
        let key = root.to_string_lossy().into_owned();
        let main_stem = self
            .store
            .get(&key)
            .and_then(|s| s.main_file)
            .and_then(|m| Path::new(&m).file_stem().map(|s| s.to_os_string()));
        let mut candidate = main_stem
            .map(|stem| {
                let mut name = stem;
                name.push(".pdf");
                root.join(name)
            })
            .filter(|p| p.is_file());
        if candidate.is_none()
            && let Ok(entries) = fs::read_dir(&root)
        {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file()
                    && p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
                {
                    candidate = Some(p);
                    break;
                }
            }
        }
        let Some(pdf_path) = candidate else {
            return Err(AppError::new(
                ErrorCode::NotFound,
                "no compiled PDF found in this project folder",
            ));
        };
        let bytes = fs::read(pdf_path)?;
        archive::export_bytes(destination, &bytes)
    }

    /// Walks `root` up to `max_depth` and returns folders containing a root `.tex` document.
    pub fn scan_for_projects(
        &self,
        root: &Path,
        max_depth: usize,
    ) -> AppResult<Vec<ProjectSummary>> {
        let canonical = dunce::canonicalize(root)?;
        if !canonical.is_dir() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                format!("`{}` is not a folder", canonical.display()),
            ));
        }
        let mut found = Vec::new();
        walk_for_projects(&canonical, 0, max_depth.min(MAX_SCAN_DEPTH), &mut found);
        found.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.path.cmp(&b.path))
        });
        Ok(found)
    }

    /// Registers discovered project folders in the store without opening editor sessions.
    pub fn add_projects(&self, paths: &[String]) -> AppResult<()> {
        for raw in paths {
            let root = dunce::canonicalize(raw)?;
            if !root.is_dir() {
                continue;
            }
            let key = root.to_string_lossy().into_owned();
            let detected = detect_direct_root_tex(&root);
            self.store.update(&key, |stored| {
                if stored.main_file.is_none() {
                    stored.main_file = detected.as_ref().map(|rel| rel.as_str().to_owned());
                }
            })?;
        }
        Ok(())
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

fn walk_for_projects(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<ProjectSummary>) {
    if out.len() >= MAX_SCAN_RESULTS {
        return;
    }
    if let Some(main_file) = detect_direct_root_tex(dir) {
        out.push(ProjectSummary {
            path: dir.to_string_lossy().into_owned(),
            name: folder_name(dir),
            main_file: Some(main_file.clone()),
            pinned: false,
            archived: false,
            tags: Vec::new(),
            origin: None,
            last_opened: 0,
            last_modified: project_mtime(dir, Some(&main_file)),
            trashed_at: None,
            exists: true,
        });
        return;
    }
    if depth >= max_depth {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        // `file_type()` does not follow symlinks, preventing directory cycles.
        if !ft.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') || SKIP_DIRS.contains(&name_str.as_ref()) {
            continue;
        }
        subdirs.push(entry.path());
    }
    subdirs.sort();
    for sub in subdirs {
        if out.len() >= MAX_SCAN_RESULTS {
            break;
        }
        walk_for_projects(&sub, depth + 1, max_depth, out);
    }
}

fn detect_direct_root_tex(dir: &Path) -> Option<RelPath> {
    let entries = fs::read_dir(dir).ok()?;
    let mut candidates = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if !ft.is_file() {
            continue;
        }
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') {
            continue;
        }
        let Ok(rel) = RelPath::new(&name_str) else {
            continue;
        };
        if classify(&rel) != FileKind::Tex {
            continue;
        }
        let path = entry.path();
        if fs::metadata(&path).ok()?.len() > MAX_ROOT_CANDIDATE_BYTES {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        if has_documentclass(&text) {
            candidates.push(rel);
        }
    }
    candidates.sort_by_key(|rel| (rel.file_name() != "main.tex", rel.as_str().to_owned()));
    candidates.into_iter().next()
}

fn project_mtime(root: &Path, main_file: Option<&RelPath>) -> u64 {
    let dir_time = file_mtime(root);
    let main_time = main_file
        .map(|rel| file_mtime(&tree::path_of(root, rel)))
        .unwrap_or(0);
    dir_time.max(main_time)
}

fn file_mtime(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

fn copy_dir_contents(src: &Path, dst: &Path) -> AppResult<()> {
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_symlink() {
            continue;
        }
        let name = entry.file_name();
        if name == ".git" || name == ".tinteiro" {
            continue;
        }
        let target = dst.join(&name);
        if ft.is_dir() {
            fs::create_dir_all(&target)?;
            copy_dir_contents(&entry.path(), &target)?;
        } else if ft.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
