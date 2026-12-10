//! Pure history logic: snapshot manifests, changed-file detection, and line diffs.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};
use ts_rs::TS;

use crate::paths::RelPath;

pub const MANIFEST_VERSION: u32 = 1;
const CONTEXT_LINES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum HistorySource {
    Git,
    Snapshots,
}

/// Summary of one historical version (a git commit or a local snapshot).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HistoryVersion {
    pub id: String,
    /// Seconds since the Unix epoch.
    #[ts(type = "number")]
    pub timestamp: u64,
    pub summary: String,
    pub source: HistorySource,
    #[serde(default)]
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileDiff {
    pub path: RelPath,
    pub added: bool,
    pub removed: bool,
    pub lines: Vec<DiffLine>,
}

/// One local snapshot: maps each project-relative file path to its SHA-256 hex digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotRecord {
    pub id: String,
    pub timestamp: u64,
    pub summary: String,
    pub files: BTreeMap<RelPath, String>,
}

/// On-disk manifest stored at `<project>/.tinteiro/history/manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotManifest {
    pub version: u32,
    pub snapshots: Vec<SnapshotRecord>,
}

impl Default for SnapshotManifest {
    fn default() -> Self {
        Self {
            version: MANIFEST_VERSION,
            snapshots: Vec::new(),
        }
    }
}

/// Paths that were added, removed, or whose content hash changed between `old` and `new`.
pub fn changed_files(
    old: &BTreeMap<RelPath, String>,
    new: &BTreeMap<RelPath, String>,
) -> Vec<RelPath> {
    let all: BTreeSet<&RelPath> = old.keys().chain(new.keys()).collect();
    all.into_iter()
        .filter(|path| old.get(*path) != new.get(*path))
        .cloned()
        .collect()
}

/// Computes a contextual line diff between `old` and `new` text for `path`.
pub fn line_diff(path: RelPath, old: Option<&[u8]>, new: Option<&[u8]>) -> FileDiff {
    let added = old.is_none() && new.is_some();
    let removed = old.is_some() && new.is_none();
    let mut lines = Vec::new();
    let old_text = std::str::from_utf8(old.unwrap_or_default());
    let new_text = std::str::from_utf8(new.unwrap_or_default());
    let (Ok(old), Ok(new)) = (old_text, new_text) else {
        return FileDiff {
            path,
            added,
            removed,
            lines,
        };
    };
    let diff = TextDiff::from_lines(old, new);
    for group in diff.grouped_ops(CONTEXT_LINES) {
        for op in group {
            for change in diff.iter_changes(&op) {
                let kind = match change.tag() {
                    ChangeTag::Equal => DiffLineKind::Context,
                    ChangeTag::Insert => DiffLineKind::Added,
                    ChangeTag::Delete => DiffLineKind::Removed,
                };
                lines.push(DiffLine {
                    kind,
                    old_line: change.old_index().map(|i| i as u32 + 1),
                    new_line: change.new_index().map(|i| i as u32 + 1),
                    text: change.value().trim_end_matches(['\r', '\n']).to_owned(),
                });
            }
        }
    }
    FileDiff {
        path,
        added,
        removed,
        lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel(path: &str) -> RelPath {
        RelPath::new(path).unwrap()
    }

    #[test]
    fn detects_added_removed_and_modified_paths() {
        let old = BTreeMap::from([
            (rel("same.tex"), "h1".into()),
            (rel("edited.tex"), "h2".into()),
            (rel("gone.tex"), "h3".into()),
        ]);
        let new = BTreeMap::from([
            (rel("same.tex"), "h1".into()),
            (rel("edited.tex"), "h2-new".into()),
            (rel("added.tex"), "h4".into()),
        ]);
        assert_eq!(
            changed_files(&old, &new),
            vec![rel("added.tex"), rel("edited.tex"), rel("gone.tex")]
        );
    }

    #[test]
    fn produces_contextual_line_diffs_for_changes_additions_and_removals() {
        let old = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n";
        let new = "l1\nl2\nl3\nl4\nl5-edit\nl6\nl7\nl8\nl9\nl10\n";
        let diff = line_diff(rel("main.tex"), Some(old.as_bytes()), Some(new.as_bytes()));
        assert!(!diff.added && !diff.removed);
        assert!(diff.lines.iter().any(|l| {
            l.kind == DiffLineKind::Removed && l.old_line == Some(5) && l.text == "l5"
        }));
        assert!(diff.lines.iter().any(|l| {
            l.kind == DiffLineKind::Added && l.new_line == Some(5) && l.text == "l5-edit"
        }));
        // Line 1 is outside the 3-line context window of line 5.
        assert!(!diff.lines.iter().any(|l| l.old_line == Some(1)));

        let created = line_diff(rel("new.tex"), None, Some(b"hello\n"));
        assert!(created.added && !created.removed);
        assert_eq!(created.lines.len(), 1);
        assert_eq!(created.lines[0].kind, DiffLineKind::Added);

        let deleted = line_diff(rel("old.tex"), Some(b"bye\n"), None);
        assert!(deleted.removed && !deleted.added);
        assert_eq!(deleted.lines.len(), 1);
        assert_eq!(deleted.lines[0].kind, DiffLineKind::Removed);
    }
}
