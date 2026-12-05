//! Types that cross the IPC boundary. TypeScript bindings are generated from them.

use std::fs::Metadata;
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use tinteiro_core::diagnostics::Diagnostic;
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::FileKind;
use ts_rs::TS;

/// An opaque token for the state of a file on disk: a hash of its size and modification time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, type = "string")]
pub struct Revision(String);

impl Revision {
    pub fn of(metadata: &Metadata) -> Self {
        let nanos = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |elapsed| elapsed.as_nanos());
        Self(format!("{:x}-{:x}", metadata.len(), nanos))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct FileContent {
    /// Line endings normalised to `\n`; they are restored when the file is written.
    pub text: String,
    pub revision: Revision,
    /// True when the file is not valid UTF-8. `text` then has replacement characters, and
    /// writing it is refused so the original bytes are never lost.
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TreeEntry {
    pub path: RelPath,
    pub name: String,
    pub is_dir: bool,
    pub kind: FileKind,
    /// Folders first, then files, each in case-insensitive order. Empty for files.
    pub children: Vec<TreeEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ProjectSnapshot {
    pub id: String,
    pub name: String,
    pub root: String,
    pub main_file: Option<RelPath>,
    pub tree: Vec<TreeEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ProjectSummary {
    pub name: String,
    pub path: String,
    pub main_file: Option<RelPath>,
    pub pinned: bool,
    pub archived: bool,
    pub tags: Vec<String>,
    pub origin: Option<String>,
    /// Seconds since the Unix epoch.
    #[ts(type = "number")]
    pub last_opened: u64,
    /// Latest modification time on disk in seconds since the Unix epoch, or 0 if unavailable.
    #[ts(type = "number")]
    pub last_modified: u64,
    /// Seconds since the Unix epoch when moved to Tinteiro's Trash, or null when active.
    #[ts(type = "number | null")]
    pub trashed_at: Option<u64>,
    /// False when the folder is gone, so the list can offer to forget it.
    pub exists: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ChangeKind {
    /// Created or modified.
    Changed,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct FsChange {
    pub rel: RelPath,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct FsChanged {
    pub project: String,
    pub changes: Vec<FsChange>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JournalEntry {
    pub rel: RelPath,
    pub text: String,
    /// Seconds since the Unix epoch.
    #[ts(type = "number")]
    pub saved_at: u64,
    /// Revision the edits were based on. Older entries may have no revision.
    #[serde(default)]
    pub base_revision: Option<Revision>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum CompileState {
    Running,
    Succeeded,
    Checked,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum CompileEngine {
    #[default]
    Tectonic,
    FastTex,
    PdfLaTeX,
    XeLaTeX,
    LuaLaTeX,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct CompileOptions {
    /// Path to the engine from the settings; the engine is searched for when it is empty.
    pub engine_path: Option<String>,
    pub engine: CompileEngine,
    pub draft: bool,
    pub halt_on_error: bool,
    pub scratch: bool,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            engine_path: None,
            engine: CompileEngine::Tectonic,
            draft: false,
            halt_on_error: true,
            scratch: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CompileStateChanged {
    pub project: String,
    pub compile: u32,
    pub state: CompileState,
    #[ts(type = "number")]
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CompileDiagnostics {
    pub project: String,
    pub compile: u32,
    pub items: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CompileLog {
    pub project: String,
    pub compile: u32,
    pub chunk: String,
}

/// What a compilation reports while it runs; the window receives each as its own event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileEvent {
    State(CompileStateChanged),
    Diagnostics(CompileDiagnostics),
    Log(CompileLog),
}
