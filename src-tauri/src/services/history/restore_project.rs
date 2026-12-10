use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::is_ignored;

use super::{
    collect_working_hashes, git_prefix, git_read_file, is_git_repo, read_manifest, run_git,
    sha256_hex, valid_blob_hash, valid_git_id, write_project_file,
};
use crate::adapters::atomic::{write_atomic, write_atomic_checked, write_atomic_new};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::Revision;
use crate::session::Session;
use crate::tree::path_of;

const POINT_PATH: &str = ".tinteiro/history/restore-point.json";
const BLOB_DIR: &str = ".tinteiro/history/blobs";

type RestorePoint = BTreeMap<RelPath, Change>;

#[derive(Clone, Serialize, Deserialize)]
struct Change {
    before: Option<String>,
    after: Option<String>,
}

impl Change {
    fn reverse(&self) -> Self {
        Self {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

pub(super) fn has_point(session: &Session) -> AppResult<bool> {
    Ok(read_point(session)?.is_some())
}

pub(super) fn run(
    session: &Session,
    version: Option<&str>,
    protected: &[RelPath],
) -> AppResult<Vec<RelPath>> {
    let previous = read_point(session)?;
    let changes = match version {
        Some(version) => plan_version(session, version, protected)?,
        None => plan_undo(session, previous.as_ref(), protected)?,
    };
    if changes.is_empty() {
        if version.is_none() && previous.is_some() {
            save_point(session, None)?;
        }
        return Ok(Vec::new());
    }

    if version.is_some() {
        save_point(session, Some(&changes))?;
    }
    let mut applied = Vec::new();
    for (rel, change) in &changes {
        if let Err(error) = apply(session, rel, change) {
            let mut rollback_failed = false;
            for path in applied.iter().rev() {
                rollback_failed |= apply(session, path, &changes[path].reverse()).is_err();
            }
            if rollback_failed {
                return Err(restore_error(
                    ErrorCode::Io,
                    "history.projectRestorePartial",
                    error.detail,
                ));
            }
            if version.is_some() {
                save_point(session, previous.as_ref())?;
            }
            return Err(error);
        }
        applied.push(rel.clone());
    }
    if version.is_none() {
        save_point(session, None)?;
    }
    Ok(applied)
}

fn plan_version(
    session: &Session,
    version: &str,
    protected: &[RelPath],
) -> AppResult<RestorePoint> {
    let (target, managed) = if is_git_repo(&session.root) {
        git_files(session, version)?
    } else {
        let manifest = read_manifest(&session.root)?;
        let record = manifest
            .snapshots
            .into_iter()
            .find(|record| record.id == version)
            .ok_or_else(|| {
                AppError::new(ErrorCode::NotFound, format!("unknown snapshot `{version}`"))
            })?;
        let mut working = BTreeMap::new();
        collect_working_hashes(&session.root, &session.root, None, &mut working)?;
        (record.files, working.into_keys().collect())
    };

    let all: BTreeSet<_> = managed.into_iter().chain(target.keys().cloned()).collect();
    let mut changes = BTreeMap::new();
    for rel in all {
        let path = source_path(session, &rel)?;
        let current = read_optional(&path)?;
        let before = current.as_deref().map(sha256_hex);
        let after = target.get(&rel).cloned();
        if before == after {
            continue;
        }
        check_protected(&rel, protected)?;
        if let Some(after) = &after {
            read_blob(session, after)?;
        }
        if let (Some(bytes), Some(hash)) = (current, &before) {
            store_blob(session, hash, &bytes)?;
        }
        changes.insert(rel, Change { before, after });
    }
    Ok(changes)
}

fn plan_undo(
    session: &Session,
    point: Option<&RestorePoint>,
    protected: &[RelPath],
) -> AppResult<RestorePoint> {
    let Some(point) = point else {
        return Ok(BTreeMap::new());
    };
    let mut changes = BTreeMap::new();
    for (rel, original) in point {
        let path = source_path(session, rel)?;
        let current = read_optional(&path)?.as_deref().map(sha256_hex);
        if current == original.before {
            continue;
        }
        if current != original.after {
            return Err(conflict(rel));
        }
        check_protected(rel, protected)?;
        if let Some(hash) = &original.before {
            read_blob(session, hash)?;
        }
        changes.insert(rel.clone(), original.reverse());
    }
    Ok(changes)
}

fn apply(session: &Session, rel: &RelPath, change: &Change) -> AppResult<()> {
    let path = source_path(session, rel)?;
    let matches = || -> AppResult<bool> {
        Ok(read_optional(&source_path(session, rel)?)?
            .as_deref()
            .map(sha256_hex)
            == change.before)
    };
    if !matches()? {
        return Err(conflict(rel));
    }
    let Some(hash) = &change.after else {
        fs::remove_file(path)?;
        return Ok(());
    };
    let data = read_blob(session, hash)?;
    if change.before.is_none() {
        return write_project_file(session, rel, &data, |destination, data| {
            if destination != path {
                return Err(io::Error::other("restore destination moved"));
            }
            write_atomic_new(destination, data)
        });
    }

    let mut stale = false;
    let result = write_atomic_checked(&path, &data, |_| {
        if matches().unwrap_or(false) {
            Ok(())
        } else {
            stale = true;
            Err(io::Error::other("file changed before restore"))
        }
    });
    if stale {
        return Err(conflict(rel));
    }
    session.note_own_write(rel, Revision::of(&result?));
    Ok(())
}

fn git_files(
    session: &Session,
    version: &str,
) -> AppResult<(BTreeMap<RelPath, String>, BTreeSet<RelPath>)> {
    valid_git_id(version)?;
    let root = &session.root;
    let prefix = git_prefix(root);
    let scope = if prefix.is_empty() { "." } else { &prefix };
    let tree = run_git(
        root,
        &["ls-tree", "-r", "-z", "--full-tree", version, "--", scope],
    )?;
    if !tree.status.success() {
        return Err(AppError::new(
            ErrorCode::NotFound,
            format!("unknown commit `{version}`"),
        ));
    }
    let mut target = BTreeMap::new();
    for entry in git_entries(&tree.stdout)? {
        let (metadata, path) = entry
            .split_once('\t')
            .ok_or_else(|| AppError::new(ErrorCode::Io, "invalid Git tree entry"))?;
        let rel = relative_git_path(path.strip_prefix(&prefix).unwrap_or(path))?;
        if is_ignored(&rel) {
            continue;
        }
        if !metadata.starts_with("100644 blob ") && !metadata.starts_with("100755 blob ") {
            return Err(path_conflict(&rel));
        }
        let bytes = git_read_file(root, version, &rel)?;
        let hash = sha256_hex(&bytes);
        store_blob(session, &hash, &bytes)?;
        target.insert(rel, hash);
    }
    let index = run_git(root, &["ls-files", "-z", "--cached", "--", "."])?;
    if !index.status.success() {
        return Err(AppError::new(ErrorCode::Io, "unable to list the Git index"));
    }
    let tracked = git_entries(&index.stdout)?
        .map(relative_git_path)
        .filter(|result| !result.as_ref().is_ok_and(is_ignored))
        .collect::<AppResult<_>>()?;
    Ok((target, tracked))
}

fn git_entries(bytes: &[u8]) -> AppResult<impl Iterator<Item = &str>> {
    let entries = std::str::from_utf8(bytes)
        .map_err(|error| AppError::new(ErrorCode::InvalidPath, error.to_string()))?;
    Ok(entries.split('\0').filter(|entry| !entry.is_empty()))
}

fn relative_git_path(path: &str) -> AppResult<RelPath> {
    let rel = RelPath::new(path)?;
    if rel.as_str() != path {
        return Err(path_conflict(&rel));
    }
    Ok(rel)
}

fn source_path(session: &Session, rel: &RelPath) -> AppResult<PathBuf> {
    if is_ignored(rel) {
        return Err(path_conflict(rel));
    }
    checked_path(session, rel)
}

fn checked_path(session: &Session, rel: &RelPath) -> AppResult<PathBuf> {
    let mut components = rel.components().peekable();
    let mut path = session.root.clone();
    while let Some(component) = components.next() {
        path.push(component);
        let Some(info) = optional(fs::symlink_metadata(&path))? else {
            return Ok(path_of(&session.root, rel));
        };
        if info.file_type().is_symlink()
            || (components.peek().is_some() && !info.is_dir())
            || (components.peek().is_none() && !info.is_file())
            || dunce::canonicalize(&path)? != path
        {
            return Err(path_conflict(rel));
        }
    }
    Ok(path)
}

fn optional<T>(result: io::Result<T>) -> AppResult<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn read_optional(path: &Path) -> AppResult<Option<Vec<u8>>> {
    optional(fs::read(path))
}

fn blob_path(hash: &str) -> AppResult<RelPath> {
    if !valid_blob_hash(hash) {
        return Err(AppError::new(
            ErrorCode::InvalidPath,
            "invalid history blob hash",
        ));
    }
    Ok(RelPath::new(&format!("{BLOB_DIR}/{hash}"))?)
}

fn store_blob(session: &Session, hash: &str, data: &[u8]) -> AppResult<()> {
    let rel = blob_path(hash)?;
    match read_optional(&checked_path(session, &rel)?)? {
        Some(existing) if existing != data => {
            Err(AppError::new(ErrorCode::Io, "history blob is damaged"))
        }
        Some(_) => Ok(()),
        None => write_project_file(session, &rel, data, write_atomic_new),
    }
}

fn read_blob(session: &Session, hash: &str) -> AppResult<Vec<u8>> {
    let data = fs::read(checked_path(session, &blob_path(hash)?)?)?;
    if sha256_hex(&data) != hash {
        return Err(AppError::new(ErrorCode::Io, "history blob is damaged"));
    }
    Ok(data)
}

fn read_point(session: &Session) -> AppResult<Option<RestorePoint>> {
    let path = checked_path(session, &RelPath::new(POINT_PATH)?)?;
    let Some(data) = read_optional(&path)? else {
        return Ok(None);
    };
    serde_json::from_slice(&data).map_err(|error| io::Error::other(error).into())
}

fn save_point(session: &Session, point: Option<&RestorePoint>) -> AppResult<()> {
    let rel = RelPath::new(POINT_PATH)?;
    checked_path(session, &rel)?;
    let data = serde_json::to_vec(&point).map_err(io::Error::other)?;
    write_project_file(session, &rel, &data, write_atomic)
}

fn check_protected(rel: &RelPath, protected: &[RelPath]) -> AppResult<()> {
    if protected.iter().any(|path| path == rel) {
        return Err(restore_error(
            ErrorCode::Conflict,
            "history.projectRestoreUnsaved",
            rel.to_string(),
        ));
    }
    Ok(())
}

fn path_conflict(rel: &RelPath) -> AppError {
    restore_error(
        ErrorCode::Conflict,
        "history.projectRestorePath",
        rel.to_string(),
    )
}

fn conflict(rel: &RelPath) -> AppError {
    restore_error(
        ErrorCode::Conflict,
        "history.projectRestoreConflict",
        rel.to_string(),
    )
}

fn restore_error(code: ErrorCode, key: &str, detail: String) -> AppError {
    let mut error = AppError::new(code, detail);
    error.message_key = key.into();
    error
}
