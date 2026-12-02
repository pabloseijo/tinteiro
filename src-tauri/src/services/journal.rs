//! The crash journal: while a buffer has unsaved edits its text is copied here, so a crash or
//! a power cut loses at most a second of typing. An entry is removed when the file is written.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tinteiro_core::paths::RelPath;

use super::{now_seconds, short_hash};
use crate::adapters::atomic::write_atomic;
use crate::error::AppResult;
use crate::model::{JournalEntry, Revision};
use crate::session::{Sessions, lock};

#[derive(Serialize, Deserialize)]
struct Stored {
    version: u32,
    #[serde(flatten)]
    entry: JournalEntry,
}

pub struct JournalService {
    sessions: Arc<Sessions>,
    /// `<data>/journal`
    root: PathBuf,
}

impl JournalService {
    pub fn new(sessions: Arc<Sessions>, root: PathBuf) -> Self {
        Self { sessions, root }
    }

    fn folder(&self, project: &str) -> PathBuf {
        self.root.join(short_hash(project))
    }

    fn file(&self, project: &str, rel: &RelPath) -> PathBuf {
        self.folder(project)
            .join(format!("{}.json", short_hash(rel.as_str())))
    }

    pub fn write(
        &self,
        project: &str,
        rel: &RelPath,
        text: &str,
        base_revision: Option<&Revision>,
    ) -> AppResult<()> {
        let session = self.sessions.get(project)?;
        // Serialised with file writes, so an entry cannot be recreated after a save removed it.
        let _guard = lock(&session.write_lock);
        let stored = Stored {
            version: 1,
            entry: JournalEntry {
                rel: rel.clone(),
                text: text.to_owned(),
                saved_at: now_seconds(),
                base_revision: base_revision.cloned(),
            },
        };
        let path = self.file(project, rel);
        fs::create_dir_all(self.folder(project))?;
        write_atomic(
            &path,
            &serde_json::to_vec(&stored).map_err(std::io::Error::other)?,
        )?;
        Ok(())
    }

    /// Entries left by a run that did not end cleanly. A damaged entry is skipped, not fatal.
    pub fn recover(&self, project: &str) -> AppResult<Vec<JournalEntry>> {
        self.sessions.get(project)?;
        let Ok(items) = fs::read_dir(self.folder(project)) else {
            return Ok(Vec::new());
        };
        let mut entries: Vec<JournalEntry> = items
            .filter_map(Result::ok)
            .filter_map(|item| fs::read(item.path()).ok())
            .filter_map(|bytes| serde_json::from_slice::<Stored>(&bytes).ok())
            .map(|stored| stored.entry)
            .collect();
        entries.sort_by(|a, b| a.rel.cmp(&b.rel));
        Ok(entries)
    }

    /// Removes one file's entry, or every entry of the project when `rel` is `None`.
    pub fn discard(&self, project: &str, rel: Option<&RelPath>) -> AppResult<()> {
        let session = self.sessions.get(project)?;
        // Serialised with file writes, so an entry cannot be recreated after a save removed it.
        let _guard = lock(&session.write_lock);
        match rel {
            Some(rel) => self.remove_entry(project, rel),
            None => match fs::remove_dir_all(self.folder(project)) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
                _ => Ok(()),
            },
        }
    }

    /// The caller holds the project's write lock.
    pub fn remove_entry(&self, project: &str, rel: &RelPath) -> AppResult<()> {
        match fs::remove_file(self.file(project, rel)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }
}
