//! `projects.json`: the list of projects the user has opened.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::adapters::atomic::write_atomic;
use crate::error::AppResult;
use crate::session::lock;

const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredProject {
    pub path: String,
    pub main_file: Option<String>,
    pub pinned: bool,
    pub last_opened: u64,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub origin: Option<String>,
    #[serde(default)]
    pub trashed_at: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct StoreFile {
    version: u32,
    projects: Vec<StoredProject>,
}

struct State {
    projects: Vec<StoredProject>,
    /// False when the file exists but could not be read. Nothing is written until a later
    /// read succeeds, so a transient failure cannot replace the user's list with an empty one.
    loaded: bool,
}

pub struct ProjectStore {
    file: PathBuf,
    state: Mutex<State>,
}

/// A missing file is an empty list, and a damaged one is set aside as `projects.json.bak`
/// rather than overwritten. Any other failure is reported.
fn read_projects(file: &Path) -> io::Result<Vec<StoredProject>> {
    match fs::read(file) {
        Ok(bytes) => Ok(serde_json::from_slice::<StoreFile>(&bytes)
            .map(|stored| stored.projects)
            .unwrap_or_else(|_| {
                let _ = fs::rename(file, file.with_extension("json.bak"));
                Vec::new()
            })),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

impl ProjectStore {
    pub fn load(file: PathBuf) -> Self {
        let (projects, loaded) = match read_projects(&file) {
            Ok(projects) => (projects, true),
            Err(_) => (Vec::new(), false),
        };
        Self {
            file,
            state: Mutex::new(State { projects, loaded }),
        }
    }

    /// Retries the read if the first one failed. Called before every change.
    fn ensure_loaded(&self, state: &mut State) -> AppResult<()> {
        if !state.loaded {
            state.projects = read_projects(&self.file)?;
            state.loaded = true;
        }
        Ok(())
    }

    pub fn all(&self) -> Vec<StoredProject> {
        lock(&self.state).projects.clone()
    }

    pub fn get(&self, path: &str) -> Option<StoredProject> {
        lock(&self.state)
            .projects
            .iter()
            .find(|project| project.path == path)
            .cloned()
    }

    /// Changes the project at `path`, creating it first when it is not in the list.
    pub fn update(&self, path: &str, change: impl FnOnce(&mut StoredProject)) -> AppResult<()> {
        let mut state = lock(&self.state);
        self.ensure_loaded(&mut state)?;
        let projects = &mut state.projects;
        let index = projects
            .iter()
            .position(|project| project.path == path)
            .unwrap_or_else(|| {
                projects.push(StoredProject {
                    path: path.to_owned(),
                    main_file: None,
                    pinned: false,
                    last_opened: 0,
                    archived: false,
                    tags: Vec::new(),
                    origin: None,
                    trashed_at: None,
                });
                projects.len() - 1
            });
        change(&mut projects[index]);
        self.save(projects)
    }

    pub fn remove(&self, path: &str) -> AppResult<Option<StoredProject>> {
        let mut state = lock(&self.state);
        self.ensure_loaded(&mut state)?;
        let pos = state.projects.iter().position(|p| p.path == path);
        let removed = pos.map(|i| state.projects.remove(i));
        self.save(&state.projects)?;
        Ok(removed)
    }

    fn save(&self, projects: &[StoredProject]) -> AppResult<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        let stored = StoreFile {
            version: VERSION,
            projects: projects.to_vec(),
        };
        write_atomic(
            &self.file,
            &serde_json::to_vec_pretty(&stored).map_err(std::io::Error::other)?,
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_read_is_an_error_not_an_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        // A folder in place of the file makes the read fail with something other than "not found".
        let unreadable = dir.path().join("projects.json");
        fs::create_dir(&unreadable).unwrap();
        assert!(read_projects(&unreadable).is_err());

        assert!(
            read_projects(&dir.path().join("missing.json"))
                .unwrap()
                .is_empty()
        );

        let damaged = dir.path().join("damaged.json");
        fs::write(&damaged, "not json").unwrap();
        assert!(read_projects(&damaged).unwrap().is_empty());
        assert!(damaged.with_extension("json.bak").is_file());
    }

    #[test]
    fn nothing_is_written_while_the_file_stays_unreadable() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("projects.json");
        fs::create_dir(&file).unwrap();
        let store = ProjectStore::load(file.clone());
        assert!(store.update("/some/project", |_| {}).is_err());
        assert!(store.remove("/some/project").is_err());
        assert!(file.is_dir());
    }
}
