//! Local reference library shared across projects, with BibTeX import/export and Zotero export refresh.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tinteiro_core::bib;
use tinteiro_core::paths::RelPath;
use ts_rs::TS;

use super::now_seconds;
use super::trash::{TrashService, TrashedReference};
use crate::adapters::atomic::write_atomic;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::session::{Sessions, lock};

const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryReference {
    pub id: String,
    pub key: String,
    pub author: String,
    pub year: String,
    pub title: String,
    pub raw_bibtex: String,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryState {
    pub references: Vec<LibraryReference>,
    #[serde(default)]
    pub zotero_export_path: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct LibraryFile {
    version: u32,
    #[serde(default)]
    references: Vec<LibraryReference>,
    #[serde(default)]
    zotero_export_path: Option<String>,
}

pub struct LibraryService {
    file: PathBuf,
    sessions: Arc<Sessions>,
    state: Mutex<LibraryState>,
}

fn read_library(file: &Path) -> LibraryState {
    match fs::read(file) {
        Ok(bytes) => serde_json::from_slice::<LibraryFile>(&bytes)
            .map(|parsed| LibraryState {
                references: parsed.references,
                zotero_export_path: parsed.zotero_export_path,
            })
            .unwrap_or(LibraryState {
                references: Vec::new(),
                zotero_export_path: None,
            }),
        Err(_) => LibraryState {
            references: Vec::new(),
            zotero_export_path: None,
        },
    }
}

impl LibraryService {
    pub fn load(file: PathBuf, sessions: Arc<Sessions>) -> Self {
        let state = read_library(&file);
        Self {
            file,
            sessions,
            state: Mutex::new(state),
        }
    }

    pub fn list(&self) -> LibraryState {
        lock(&self.state).clone()
    }

    /// Parses raw BibTeX, disambiguating duplicate citation keys, and appends to the library.
    pub fn add_bibtex(
        &self,
        source_text: &str,
        source_tag: Option<&str>,
    ) -> AppResult<Vec<LibraryReference>> {
        let blocks = split_bibtex_entries(source_text);
        if blocks.is_empty() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "no valid BibTeX entries found",
            ));
        }

        let mut state = lock(&self.state);
        let mut added = Vec::new();
        for raw in blocks {
            let Some(meta) = bib::parse(&raw).into_iter().next() else {
                continue;
            };
            let unique_key = next_unique_key(&meta.key, &state.references);
            let final_raw = if unique_key == meta.key {
                raw
            } else {
                replace_bibtex_key(&raw, &meta.key, &unique_key)
            };
            let item = LibraryReference {
                id: format!("ref-{}-{}", now_seconds(), state.references.len() + 1),
                key: unique_key,
                author: meta.author,
                year: meta.year,
                title: meta.title,
                raw_bibtex: final_raw,
                source: source_tag.map(str::to_owned),
            };
            state.references.push(item.clone());
            added.push(item);
        }
        if added.is_empty() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "no valid BibTeX entries found",
            ));
        }
        self.save(&state)?;
        Ok(added)
    }

    pub fn import_bibtex_file(&self, path: &Path) -> AppResult<Vec<LibraryReference>> {
        let content = fs::read_to_string(path)?;
        self.add_bibtex(&content, Some("import"))
    }

    pub fn export_bibtex_file(&self, destination: &Path) -> AppResult<()> {
        let state = lock(&self.state);
        let mut out = String::new();
        for item in &state.references {
            out.push_str(item.raw_bibtex.trim());
            out.push_str("\n\n");
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        write_atomic(destination, out.as_bytes())?;
        Ok(())
    }

    pub fn set_zotero_export_path(&self, path: Option<String>) -> AppResult<LibraryState> {
        let mut state = lock(&self.state);
        state.zotero_export_path = path.map(|p| p.trim().to_owned()).filter(|p| !p.is_empty());
        self.save(&state)?;
        Ok(state.clone())
    }

    /// Export-based Zotero refresh: reads the configured `.bib` export file, updates existing
    /// Zotero-sourced entries in place, and adds new ones without touching manual entries.
    pub fn refresh_zotero(&self) -> AppResult<LibraryState> {
        let export_path = {
            let state = lock(&self.state);
            state.zotero_export_path.clone()
        };
        let Some(path_str) = export_path else {
            return Err(AppError::new(
                ErrorCode::NotFound,
                "no Zotero BibTeX export file configured",
            ));
        };
        let content = fs::read_to_string(Path::new(&path_str))?;
        let blocks = split_bibtex_entries(&content);
        let mut state = lock(&self.state);
        for raw in blocks {
            let Some(meta) = bib::parse(&raw).into_iter().next() else {
                continue;
            };
            if let Some(existing) = state.references.iter_mut().find(|r| {
                r.source.as_deref() == Some("zotero") && r.key.eq_ignore_ascii_case(&meta.key)
            }) {
                existing.author = meta.author;
                existing.year = meta.year;
                existing.title = meta.title;
                existing.raw_bibtex = raw;
            } else {
                let unique_key = next_unique_key(&meta.key, &state.references);
                let final_raw = if unique_key == meta.key {
                    raw
                } else {
                    replace_bibtex_key(&raw, &meta.key, &unique_key)
                };
                let next_id = state.references.len() + 1;
                state.references.push(LibraryReference {
                    id: format!("zotero-{}-{}", now_seconds(), next_id),
                    key: unique_key,
                    author: meta.author,
                    year: meta.year,
                    title: meta.title,
                    raw_bibtex: final_raw,
                    source: Some("zotero".to_owned()),
                });
            }
        }
        self.save(&state)?;
        Ok(state.clone())
    }

    /// Moves a reference to Trash. Project `.bib` files that already copied it are untouched.
    pub fn remove_to_trash(&self, id: &str, trash: &TrashService) -> AppResult<()> {
        let removed = {
            let mut state = lock(&self.state);
            let Some(pos) = state.references.iter().position(|r| r.id == id) else {
                return Ok(());
            };
            let item = state.references.remove(pos);
            self.save(&state)?;
            item
        };
        trash.push_reference(TrashedReference {
            id: removed.id,
            key: removed.key,
            title: removed.title,
            raw_bibtex: removed.raw_bibtex,
            trashed_at: now_seconds(),
        })
    }

    /// Restores a trashed reference back into the library.
    pub fn restore_trashed(&self, trashed: TrashedReference) -> AppResult<()> {
        let meta = bib::parse(&trashed.raw_bibtex).into_iter().next();
        let mut state = lock(&self.state);
        let unique_key = next_unique_key(&trashed.key, &state.references);
        let raw_bibtex = if unique_key == trashed.key {
            trashed.raw_bibtex
        } else {
            replace_bibtex_key(&trashed.raw_bibtex, &trashed.key, &unique_key)
        };
        state.references.push(LibraryReference {
            id: trashed.id,
            key: unique_key,
            author: meta.as_ref().map(|m| m.author.clone()).unwrap_or_default(),
            year: meta.as_ref().map(|m| m.year.clone()).unwrap_or_default(),
            title: meta
                .as_ref()
                .map(|m| m.title.clone())
                .filter(|t| !t.is_empty())
                .unwrap_or(trashed.title),
            raw_bibtex,
            source: None,
        });
        self.save(&state)
    }

    /// Ensures the project's bibliography file contains a local copy of this reference and
    /// returns its citation key so the editor can insert `\cite{key}`.
    pub fn ensure_project_entry(
        &self,
        project_id: &str,
        bib_rel: &RelPath,
        reference_id: &str,
    ) -> AppResult<String> {
        let reference = {
            let state = lock(&self.state);
            state
                .references
                .iter()
                .find(|r| r.id == reference_id)
                .cloned()
                .ok_or_else(|| AppError::new(ErrorCode::NotFound, "reference not found"))?
        };
        let session = self.sessions.get(project_id)?;
        let _guard = lock(&session.write_lock);
        let bib_path = session.resolve_entry(bib_rel)?;
        let existing = if bib_path.is_file() {
            fs::read_to_string(&bib_path)?
        } else {
            String::new()
        };
        let already_present = bib::parse(&existing)
            .iter()
            .any(|entry| entry.key.eq_ignore_ascii_case(&reference.key));
        if !already_present {
            let mut updated = existing;
            if !updated.is_empty() && !updated.ends_with('\n') {
                updated.push('\n');
            }
            if !updated.is_empty() {
                updated.push('\n');
            }
            updated.push_str(reference.raw_bibtex.trim());
            updated.push('\n');
            if let Some(parent) = bib_path.parent() {
                fs::create_dir_all(parent)?;
            }
            write_atomic(&bib_path, updated.as_bytes())?;
            if let Ok(meta) = fs::metadata(&bib_path) {
                session.note_own_write(bib_rel, crate::model::Revision::of(&meta));
            }
        }
        Ok(reference.key)
    }

    fn save(&self, state: &LibraryState) -> AppResult<()> {
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent)?;
        }
        let payload = LibraryFile {
            version: VERSION,
            references: state.references.clone(),
            zotero_export_path: state.zotero_export_path.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&payload).map_err(io::Error::other)?;
        write_atomic(&self.file, &bytes)?;
        Ok(())
    }
}

fn next_unique_key(base: &str, existing: &[LibraryReference]) -> String {
    if !existing.iter().any(|r| r.key.eq_ignore_ascii_case(base)) {
        return base.to_owned();
    }
    let mut suffix = 2u32;
    loop {
        let candidate = format!("{base}-{suffix}");
        if !existing
            .iter()
            .any(|r| r.key.eq_ignore_ascii_case(&candidate))
        {
            return candidate;
        }
        suffix += 1;
    }
}

fn replace_bibtex_key(raw: &str, old_key: &str, new_key: &str) -> String {
    if let Some(brace) = raw.find('{')
        && let Some(rel_pos) = raw[brace + 1..].find(old_key)
    {
        let start = brace + 1 + rel_pos;
        let end = start + old_key.len();
        let mut out = String::with_capacity(raw.len() + new_key.len());
        out.push_str(&raw[..start]);
        out.push_str(new_key);
        out.push_str(&raw[end..]);
        return out;
    }
    raw.to_owned()
}

fn split_bibtex_entries(source: &str) -> Vec<String> {
    let mut starts = Vec::new();
    let mut offset = 0usize;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix('@')
            && let Some((kind, _)) = rest.split_once(['{', '('])
        {
            let kind = kind.trim();
            if !kind.is_empty()
                && kind.bytes().all(|b| b.is_ascii_alphabetic())
                && !kind.eq_ignore_ascii_case("comment")
                && !kind.eq_ignore_ascii_case("preamble")
                && !kind.eq_ignore_ascii_case("string")
            {
                let start = offset + (line.len() - trimmed.len());
                starts.push(start);
            }
        }
        offset += line.len();
    }
    starts
        .iter()
        .enumerate()
        .map(|(idx, &start)| {
            let end = starts.get(idx + 1).copied().unwrap_or(source.len());
            source[start..end].trim().to_owned()
        })
        .filter(|entry| !entry.is_empty())
        .collect()
}
