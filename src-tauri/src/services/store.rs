//! `projects.json`: the list of projects the user has opened.

use std::fs;
use std::path::PathBuf;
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
}

#[derive(Serialize, Deserialize)]
struct StoreFile {
    version: u32,
    projects: Vec<StoredProject>,
}

pub struct ProjectStore {
    file: PathBuf,
    projects: Mutex<Vec<StoredProject>>,
}

impl ProjectStore {
    /// A file that cannot be parsed is set aside as `projects.json.bak` rather than overwritten,
    /// so the user's list is never destroyed by a bug or a hand edit.
    pub fn load(file: PathBuf) -> Self {
        let projects = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice::<StoreFile>(&bytes)
                .map(|stored| stored.projects)
                .unwrap_or_else(|_| {
                    let _ = fs::rename(&file, file.with_extension("json.bak"));
                    Vec::new()
                }),
            Err(_) => Vec::new(),
        };
        Self {
            file,
            projects: Mutex::new(projects),
        }
    }

    pub fn all(&self) -> Vec<StoredProject> {
        lock(&self.projects).clone()
    }

    pub fn get(&self, path: &str) -> Option<StoredProject> {
        lock(&self.projects)
            .iter()
            .find(|project| project.path == path)
            .cloned()
    }

    /// Changes the project at `path`, creating it first when it is not in the list.
    pub fn update(&self, path: &str, change: impl FnOnce(&mut StoredProject)) -> AppResult<()> {
        let mut projects = lock(&self.projects);
        let index = projects
            .iter()
            .position(|project| project.path == path)
            .unwrap_or_else(|| {
                projects.push(StoredProject {
                    path: path.to_owned(),
                    main_file: None,
                    pinned: false,
                    last_opened: 0,
                });
                projects.len() - 1
            });
        change(&mut projects[index]);
        self.save(&projects)
    }

    pub fn remove(&self, path: &str) -> AppResult<()> {
        let mut projects = lock(&self.projects);
        projects.retain(|project| project.path != path);
        self.save(&projects)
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
