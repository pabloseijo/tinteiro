//! Reading, writing and reorganising the files of an open project. Every path arrives as a
//! `RelPath` and is resolved against the project root, so nothing outside it can be touched.

use std::cell::Cell;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;
use std::sync::Arc;

use tinteiro_core::paths::RelPath;
use tinteiro_core::text::{LineEnding, to_lf};

use super::journal::JournalService;
use super::search::{SearchPreview, SearchQuery};
use super::store::ProjectStore;
use crate::adapters::atomic::write_atomic_checked;
use crate::adapters::trash::move_to_trash;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::{FileContent, Revision, TreeEntry};
use crate::session::{Session, Sessions, lock};
use crate::tree;

pub struct FileService {
    sessions: Arc<Sessions>,
    store: Arc<ProjectStore>,
    journal: Arc<JournalService>,
}

impl FileService {
    pub fn new(
        sessions: Arc<Sessions>,
        store: Arc<ProjectStore>,
        journal: Arc<JournalService>,
    ) -> Self {
        Self {
            sessions,
            store,
            journal,
        }
    }

    pub fn read(&self, project: &str, rel: &RelPath) -> AppResult<FileContent> {
        let session = self.sessions.get(project)?;
        let path = session.resolve_existing(rel)?;
        let metadata = fs::metadata(&path)?;
        if !metadata.is_file() {
            return Err(not_a_file(rel));
        }
        // The revision is taken before the bytes. If the file changes in between, the caller
        // holds a revision older than its text, and its next write is rejected as a conflict
        // instead of silently overwriting the newer content.
        let revision = Revision::of(&metadata);
        let bytes = fs::read(&path)?;
        let (text, read_only) = match String::from_utf8(bytes) {
            Ok(text) => (text, false),
            Err(invalid) => (
                String::from_utf8_lossy(invalid.as_bytes()).into_owned(),
                true,
            ),
        };
        Ok(FileContent {
            text: to_lf(&text),
            revision,
            read_only,
        })
    }

    pub fn read_binary(&self, project: &str, rel: &RelPath) -> AppResult<Vec<u8>> {
        const MAX_BINARY_READ_BYTES: u64 = 25 * 1024 * 1024;
        let session = self.sessions.get(project)?;
        let path = session.resolve_existing(rel)?;
        let meta = fs::metadata(&path)?;
        if meta.len() > MAX_BINARY_READ_BYTES {
            return Err(AppError::new(
                ErrorCode::Io,
                "binary asset exceeds 25 MiB preview limit",
            ));
        }
        Ok(fs::read(path)?)
    }

    pub fn preview_search(&self, project: &str, query: &SearchQuery) -> AppResult<SearchPreview> {
        let session = self.sessions.get(project)?;
        lock(&session.search).preview(&session, query)
    }

    pub fn apply_search(
        &self,
        project: &str,
        preview: Option<u32>,
        protected: &[RelPath],
    ) -> AppResult<Vec<RelPath>> {
        let session = self.sessions.get(project)?;
        let result = lock(&session.search).apply(&session, preview, protected);
        // These writes bypass the watcher, including when a failed batch was rolled back.
        lock(&session.index).clear();
        result
    }

    /// Replaces the file with `text` if it is still at `expected`. The file keeps the line
    /// endings it had, and is replaced atomically.
    pub fn write(
        &self,
        project: &str,
        rel: &RelPath,
        text: &str,
        expected: &Revision,
    ) -> AppResult<Revision> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let path = session.resolve_existing(rel)?;
        let metadata = fs::metadata(&path)?;
        if !metadata.is_file() {
            return Err(not_a_file(rel));
        }
        if Revision::of(&metadata) != *expected {
            return Err(conflict(rel));
        }
        let current = String::from_utf8(fs::read(&path)?).map_err(|_| {
            AppError::new(
                ErrorCode::ReadOnly,
                format!("`{rel}` is not valid UTF-8 and would be damaged by writing it"),
            )
        })?;
        let bytes = LineEnding::detect(&current).apply(&to_lf(text));

        // The check above and the rename are not one step. Checking again right before the
        // rename leaves a window of microseconds instead of the whole read-and-encode time.
        let raced = Cell::new(false);
        let written =
            write_atomic_checked(&path, bytes.as_bytes(), |temp| match fs::metadata(&path) {
                Ok(now) if Revision::of(&now) == *expected => {
                    // Recorded before the rename, so the watcher can never see the new file first.
                    session.note_own_write(rel, Revision::of(temp));
                    Ok(())
                }
                Ok(_) => {
                    raced.set(true);
                    Err(io::Error::other("the file changed before the rename"))
                }
                Err(error) => Err(error),
            })
            .map_err(|error| {
                if raced.get() {
                    conflict(rel)
                } else {
                    error.into()
                }
            })?;

        let revision = Revision::of(&written);
        // A leftover journal entry only offers a recovery that is no longer needed.
        let _ = self.journal.remove_entry(project, rel);
        Ok(revision)
    }

    pub fn create_file(&self, project: &str, rel: &RelPath) -> AppResult<TreeEntry> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let path = session.resolve_entry(rel)?;
        OpenOptions::new().write(true).create_new(true).open(path)?;
        Ok(tree::entry_at(&session.root, rel)?)
    }

    pub fn create_dir(&self, project: &str, rel: &RelPath) -> AppResult<TreeEntry> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        fs::create_dir(session.resolve_entry(rel)?)?;
        Ok(tree::entry_at(&session.root, rel)?)
    }

    pub fn rename(&self, project: &str, rel: &RelPath, new_name: &str) -> AppResult<TreeEntry> {
        if new_name.contains(['/', '\\']) {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "a name cannot contain a path separator",
            ));
        }
        let target = match rel.parent() {
            Some(parent) => parent.join(new_name)?,
            None => RelPath::new(new_name)?,
        };
        self.relocate(project, rel, &target)
    }

    /// Moves `rel` into `new_parent`, or into the project root when it is `None`.
    pub fn move_entry(
        &self,
        project: &str,
        rel: &RelPath,
        new_parent: Option<&RelPath>,
    ) -> AppResult<TreeEntry> {
        let target = match new_parent {
            Some(parent) => parent.join(rel.file_name())?,
            None => RelPath::new(rel.file_name())?,
        };
        self.relocate(project, rel, &target)
    }

    pub fn trash(&self, project: &str, rel: &RelPath) -> AppResult<()> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let path = session.resolve_entry(rel)?;
        fs::symlink_metadata(&path)?;
        move_to_trash(&path)?;
        self.follow_main_file(&session, rel, None);
        Ok(())
    }

    /// Copies external files (images, `.tex`, `.bib`, assets) safely into the project root or
    /// `folder`, auto-disambiguating colliding filenames (`name-1.ext`) without overwriting.
    pub fn import_files(
        &self,
        project: &str,
        folder: Option<&RelPath>,
        sources: &[std::path::PathBuf],
    ) -> AppResult<Vec<TreeEntry>> {
        const MAX_IMPORT_BYTES: u64 = 50 * 1024 * 1024;
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        if let Some(dir) = folder {
            let dir_path = session.resolve_entry(dir)?;
            if !dir_path.is_dir() {
                return Err(AppError::new(
                    ErrorCode::InvalidPath,
                    format!("`{dir}` is not a folder"),
                ));
            }
        }
        let mut imported = Vec::with_capacity(sources.len());
        for src in sources {
            let meta = fs::metadata(src)?;
            if !meta.is_file() {
                return Err(AppError::new(
                    ErrorCode::InvalidPath,
                    format!("`{}` is not a regular file", src.display()),
                ));
            }
            if meta.len() > MAX_IMPORT_BYTES {
                return Err(AppError::new(
                    ErrorCode::InvalidPath,
                    format!("`{}` exceeds the 50 MiB import limit", src.display()),
                ));
            }
            let raw_name = src
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| AppError::new(ErrorCode::InvalidPath, "invalid source filename"))?;
            if raw_name.starts_with('.') {
                return Err(AppError::new(
                    ErrorCode::InvalidPath,
                    format!("hidden file `{raw_name}` cannot be imported"),
                ));
            }
            let stem = Path::new(raw_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(raw_name);
            let ext = Path::new(raw_name).extension().and_then(|e| e.to_str());

            let mut rel: Option<RelPath> = None;
            for attempt in 0u32..1000 {
                let candidate_name = if attempt == 0 {
                    raw_name.to_owned()
                } else if let Some(ext) = ext {
                    format!("{stem}-{attempt}.{ext}")
                } else {
                    format!("{stem}-{attempt}")
                };
                let candidate_rel = match folder {
                    Some(dir) => dir.join(&candidate_name)?,
                    None => RelPath::new(&candidate_name)?,
                };
                let candidate_path = session.resolve_entry(&candidate_rel)?;
                if fs::symlink_metadata(&candidate_path).is_err() {
                    fs::copy(src, &candidate_path)?;
                    rel = Some(candidate_rel);
                    break;
                }
            }
            let final_rel = rel.ok_or_else(|| {
                AppError::new(
                    ErrorCode::AlreadyExists,
                    format!("too many copies of `{raw_name}`"),
                )
            })?;
            imported.push(tree::entry_at(&session.root, &final_rel)?);
        }
        Ok(imported)
    }

    /// Writes a new binary file (such as a pasted clipboard screenshot) into the project,
    /// creating missing parent directories inside the project and refusing to overwrite.
    pub fn save_binary(&self, project: &str, rel: &RelPath, bytes: &[u8]) -> AppResult<TreeEntry> {
        const MAX_BINARY_WRITE_BYTES: usize = 25 * 1024 * 1024;
        if bytes.len() > MAX_BINARY_WRITE_BYTES {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "pasted binary exceeds the 25 MiB limit",
            ));
        }
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        if let Some(parent) = rel.parent() {
            let parent_path = session.resolve_entry(&parent)?;
            fs::create_dir_all(&parent_path)?;
        }
        let path = session.resolve_entry(rel)?;
        if fs::symlink_metadata(&path).is_ok() {
            return Err(AppError::new(
                ErrorCode::AlreadyExists,
                format!("`{rel}` already exists"),
            ));
        }
        fs::write(&path, bytes)?;
        Ok(tree::entry_at(&session.root, rel)?)
    }

    fn relocate(&self, project: &str, from: &RelPath, to: &RelPath) -> AppResult<TreeEntry> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        if to.as_str().starts_with(&format!("{from}/")) {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                format!("`{from}` cannot be moved into itself"),
            ));
        }
        let source = session.resolve_entry(from)?;
        fs::symlink_metadata(&source)?;
        let destination = session.resolve_entry(to)?;
        // Windows and Unix `rename` replace an existing file without asking. The only
        // existing destination allowed is the source itself under another letter case.
        if fs::symlink_metadata(&destination).is_ok() && !is_case_only_rename(&source, &destination)
        {
            return Err(AppError::new(
                ErrorCode::AlreadyExists,
                format!("`{to}` already exists"),
            ));
        }
        fs::rename(&source, &destination)?;
        self.follow_main_file(&session, from, Some(to));
        Ok(tree::entry_at(&session.root, to)?)
    }

    /// Keeps the main file pointing at the same document after it, or a folder above it, is
    /// renamed, moved or trashed.
    fn follow_main_file(&self, session: &Session, from: &RelPath, to: Option<&RelPath>) {
        let Some(main) = session.main_file() else {
            return;
        };
        let new_main = if main == *from {
            to.cloned()
        } else if let Some(inside) = main.as_str().strip_prefix(&format!("{from}/")) {
            to.and_then(|to| to.join(inside).ok())
        } else {
            return;
        };
        session.set_main_file(new_main.clone());
        // The list is rebuilt by detection on the next open if this write fails.
        let _ = self
            .store
            .update(&session.root.to_string_lossy(), |stored| {
                stored.main_file = new_main.map(|main| main.as_str().to_owned());
            });
    }
}

/// The only existing destination a rename may target is the source itself under another
/// letter case (`a.tex` to `A.tex` on a case-insensitive disk). Comparing resolved paths alone
/// would also accept a link and the file it points to, and the rename would destroy one of them.
fn is_case_only_rename(source: &Path, destination: &Path) -> bool {
    let lowercase = |path: &Path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
    };
    source.parent() == destination.parent()
        && lowercase(source) == lowercase(destination)
        && matches!((dunce::canonicalize(source), dunce::canonicalize(destination)), (Ok(a), Ok(b)) if a == b)
}

fn not_a_file(rel: &RelPath) -> AppError {
    AppError::new(ErrorCode::InvalidPath, format!("`{rel}` is not a file"))
}

fn conflict(rel: &RelPath) -> AppError {
    AppError::new(
        ErrorCode::Conflict,
        format!("`{rel}` changed on disk since it was read"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_same_entry_under_another_case_may_be_renamed_onto() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.tex");
        let other = dir.path().join("other.tex");
        fs::write(&real, "x").unwrap();
        fs::write(&other, "y").unwrap();
        assert!(is_case_only_rename(&real, &real));
        assert!(!is_case_only_rename(&other, &real));
        assert!(!is_case_only_rename(&real, &dir.path().join("missing.tex")));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_may_not_be_renamed_onto_the_file_it_points_to() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.tex");
        let alias = dir.path().join("alias.tex");
        fs::write(&real, "content").unwrap();
        std::os::unix::fs::symlink(&real, &alias).unwrap();
        assert!(!is_case_only_rename(&alias, &real));
        assert!(!is_case_only_rename(&real, &alias));
    }
}
