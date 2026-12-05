//! Local trash metadata for retention settings and trashed reference records.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::now_seconds;
use crate::adapters::atomic::write_atomic;
use crate::error::AppResult;
use crate::session::lock;

const VERSION: u32 = 1;
const SECONDS_PER_DAY: u64 = 86_400;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrashedReference {
    pub id: String,
    pub key: String,
    pub title: String,
    pub raw_bibtex: String,
    #[ts(type = "number")]
    pub trashed_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrashState {
    /// When `Some(days)` (for example `Some(30)`), expired trash records are purged automatically.
    /// External project folders on disk are never deleted automatically.
    pub retention_days: Option<u32>,
    pub references: Vec<TrashedReference>,
}

#[derive(Serialize, Deserialize)]
struct TrashFile {
    version: u32,
    #[serde(default)]
    retention_days: Option<u32>,
    #[serde(default)]
    references: Vec<TrashedReference>,
}

pub struct TrashService {
    file: PathBuf,
    state: Mutex<TrashState>,
}

fn read_state(file: &Path) -> TrashState {
    match fs::read(file) {
        Ok(bytes) => serde_json::from_slice::<TrashFile>(&bytes)
            .map(|parsed| TrashState {
                retention_days: parsed.retention_days,
                references: parsed.references,
            })
            .unwrap_or(TrashState {
                retention_days: Some(30),
                references: Vec::new(),
            }),
        Err(err) if err.kind() == io::ErrorKind::NotFound => TrashState {
            retention_days: Some(30),
            references: Vec::new(),
        },
        Err(_) => TrashState {
            retention_days: Some(30),
            references: Vec::new(),
        },
    }
}

impl TrashService {
    pub fn load(file: PathBuf) -> Self {
        let state = read_state(&file);
        Self {
            file,
            state: Mutex::new(state),
        }
    }

    pub fn get(&self) -> TrashState {
        lock(&self.state).clone()
    }

    pub fn set_retention(&self, days: Option<u32>) -> AppResult<TrashState> {
        let mut state = lock(&self.state);
        state.retention_days = days.filter(|&d| d > 0);
        self.save(&state)?;
        Ok(state.clone())
    }

    pub fn push_reference(&self, reference: TrashedReference) -> AppResult<()> {
        let mut state = lock(&self.state);
        state.references.retain(|r| r.id != reference.id);
        state.references.push(reference);
        self.save(&state)
    }

    pub fn restore_reference(&self, id: &str) -> AppResult<Option<TrashedReference>> {
        let mut state = lock(&self.state);
        let Some(pos) = state.references.iter().position(|r| r.id == id) else {
            return Ok(None);
        };
        let removed = state.references.remove(pos);
        self.save(&state)?;
        Ok(Some(removed))
    }

    pub fn delete_reference(&self, id: &str) -> AppResult<()> {
        let mut state = lock(&self.state);
        state.references.retain(|r| r.id != id);
        self.save(&state)
    }

    /// Removes trashed reference records older than the configured retention period.
    pub fn purge_expired_at(&self, now: u64) -> AppResult<usize> {
        let mut state = lock(&self.state);
        let Some(days) = state.retention_days else {
            return Ok(0);
        };
        let cutoff = now.saturating_sub(u64::from(days) * SECONDS_PER_DAY);
        let before = state.references.len();
        state.references.retain(|r| r.trashed_at > cutoff);
        let removed = before - state.references.len();
        if removed > 0 {
            self.save(&state)?;
        }
        Ok(removed)
    }

    pub fn purge_expired(&self) -> AppResult<usize> {
        self.purge_expired_at(now_seconds())
    }

    fn save(&self, state: &TrashState) -> AppResult<()> {
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent)?;
        }
        let payload = TrashFile {
            version: VERSION,
            retention_days: state.retention_days,
            references: state.references.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&payload).map_err(io::Error::other)?;
        write_atomic(&self.file, &bytes)?;
        Ok(())
    }
}
