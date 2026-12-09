//! Project version history: reads commits through `git` when the project is in a repository,
//! or stores content-addressed snapshots under `<project>/.tinteiro/history/` otherwise.

mod restore_project;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use sha2::{Digest, Sha256};
use tinteiro_core::history::{
    FileDiff, HistorySource, HistoryVersion, MANIFEST_VERSION, SnapshotManifest, SnapshotRecord,
    changed_files, line_diff,
};
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::is_ignored;

use super::{archive, now_seconds};
use crate::adapters::atomic::{write_atomic, write_atomic_new};
use crate::engines::{CompileJob, Compiler, Tectonic, discover};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::Revision;
use crate::session::{Session, Sessions, lock};

/// Files larger than this are omitted from local snapshots so binaries do not bloat `.tinteiro/`.
const MAX_SNAPSHOT_BYTES: u64 = 5 * 1024 * 1024;
const GIT_LOG_LIMIT: &str = "50";
const LABELS_PATH: &str = ".tinteiro/history/labels.json";

type VersionLabels = BTreeMap<String, BTreeSet<String>>;

pub struct HistoryService {
    sessions: Arc<Sessions>,
    builds: PathBuf,
}

impl HistoryService {
    pub fn new(sessions: Arc<Sessions>, builds: PathBuf) -> Self {
        Self { sessions, builds }
    }

    pub fn list(&self, project: &str) -> AppResult<Vec<HistoryVersion>> {
        let session = self.sessions.get(project)?;
        let mut versions = if is_git_repo(&session.root) {
            git_list(&session.root)
        } else {
            snapshot_list(&session.root)
        }?;
        let mut labels = read_labels(&session)?;
        for version in &mut versions {
            if let Some(version_labels) = labels.remove(&version.id) {
                version.labels = version_labels.into_iter().collect();
            }
        }
        Ok(versions)
    }

    /// Updates a project-local label on a snapshot or Git commit.
    pub fn set_label(&self, project: &str, version: &str, label: &str, add: bool) -> AppResult<()> {
        let label = label.trim();
        if label.is_empty() {
            return Err(AppError::new(ErrorCode::InvalidPath, "empty history label"));
        }
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let version = resolve_version_id(&session.root, version)?;
        let mut labels = read_labels(&session)?;
        let version_labels = labels.entry(version.clone()).or_default();
        let changed = if add {
            version_labels.insert(label.to_owned())
        } else {
            version_labels.remove(label)
        };
        if changed {
            if version_labels.is_empty() {
                labels.remove(&version);
            }
            let bytes = serde_json::to_vec_pretty(&labels).map_err(std::io::Error::other)?;
            write_project_file(&session, &RelPath::new(LABELS_PATH)?, &bytes, write_atomic)?;
        }
        Ok(())
    }

    /// Saves a snapshot in non-git projects. Returns `None` in git projects or when nothing changed.
    pub fn snapshot(&self, project: &str, summary: &str) -> AppResult<Option<HistoryVersion>> {
        let session = self.sessions.get(project)?;
        if is_git_repo(&session.root) {
            return Ok(None);
        }
        let _guard = lock(&session.write_lock);
        let label = if summary.trim().is_empty() {
            "Snapshot"
        } else {
            summary.trim()
        };
        Ok(take_snapshot_locked(&session.root, label)?.map(record_to_version))
    }

    pub fn diff(&self, project: &str, version_id: &str) -> AppResult<Vec<FileDiff>> {
        let session = self.sessions.get(project)?;
        if is_git_repo(&session.root) {
            git_diff(&session.root, version_id)
        } else {
            snapshot_diff(&session.root, version_id)
        }
    }

    /// Compares `from_version` against `to_version`, or against the working tree when `None`.
    pub fn compare(
        &self,
        project: &str,
        from_version: &str,
        to_version: Option<&str>,
    ) -> AppResult<Vec<FileDiff>> {
        let session = self.sessions.get(project)?;
        if is_git_repo(&session.root) {
            git_compare(&session.root, from_version, to_version)
        } else {
            snapshot_compare(&session.root, from_version, to_version)
        }
    }

    /// Writes the selected historical sources to a ZIP without restoring the working tree.
    pub fn export_zip(&self, project: &str, version_id: &str, destination: &Path) -> AppResult<()> {
        let session = self.sessions.get(project)?;
        fs::create_dir_all(&self.builds)?;
        let scratch = tempfile::tempdir_in(&self.builds)?;
        export_version(&session.root, version_id, scratch.path())?;
        archive::export_zip(scratch.path(), destination)
    }

    /// Compiles a historical version in an isolated temporary directory under the build cache
    /// without touching the project folder, returning the PDF bytes.
    pub fn compile_pdf(&self, project: &str, version_id: &str) -> AppResult<Vec<u8>> {
        let session = self.sessions.get(project)?;
        let main = session
            .main_file()
            .ok_or_else(|| AppError::new(ErrorCode::NoMainFile, "the project has no main file"))?;
        let exe = discover(None).ok_or_else(|| {
            AppError::new(ErrorCode::EngineMissing, "no tectonic executable was found")
        })?;
        fs::create_dir_all(&self.builds)?;
        let scratch = tempfile::tempdir_in(&self.builds)?;
        let src_dir = scratch.path().join("src");
        let out_dir = scratch.path().join("out");
        fs::create_dir_all(&src_dir)?;
        fs::create_dir_all(&out_dir)?;

        export_version(&session.root, version_id, &src_dir)?;

        let pdf = out_dir.join(format!("{}.pdf", main.file_name().trim_end_matches(".tex")));
        let output = Tectonic { exe }
            .command(&CompileJob {
                main,
                root: src_dir,
                out_dir,
                draft: false,
                halt_on_error: true,
                fast_pass: false,
            })
            .stdin(Stdio::null())
            .output()?;
        if !output.status.success() || !pdf.is_file() {
            return Err(AppError::new(
                ErrorCode::Io,
                "failed to compile historical version",
            ));
        }
        Ok(fs::read(&pdf)?)
    }

    /// Restores `rel` from `version_id`, writing atomically inside the project. In snapshot mode,
    /// the current state is saved as a snapshot first so nothing is ever lost.
    pub fn restore(&self, project: &str, version_id: &str, rel: &RelPath) -> AppResult<()> {
        self.restore_file(project, version_id, rel, true)
    }

    /// Recovers a historical file only while its destination is vacant.
    pub fn recover(&self, project: &str, version_id: &str, rel: &RelPath) -> AppResult<()> {
        self.restore_file(project, version_id, rel, false)
    }

    /// Reports whether the project has a durable point from a previous restore.
    pub fn has_restore_point(&self, project: &str) -> AppResult<bool> {
        let session = self.sessions.get(project)?;
        restore_project::has_point(&session)
    }

    /// Restores the selected version, or reverses the last restore when no version is supplied.
    pub fn restore_project(
        &self,
        project: &str,
        version: Option<&str>,
        protected: &[RelPath],
    ) -> AppResult<Vec<RelPath>> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        restore_project::run(&session, version, protected)
    }

    fn restore_file(
        &self,
        project: &str,
        version_id: &str,
        rel: &RelPath,
        replace: bool,
    ) -> AppResult<()> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let bytes = if is_git_repo(&session.root) {
            git_read_file(&session.root, version_id, rel)?
        } else {
            let bytes = snapshot_read_file(&session.root, version_id, rel)?;
            if replace {
                let _ = take_snapshot_locked(&session.root, "Before restore")?;
            }
            bytes
        };
        let write = if replace {
            write_atomic
        } else {
            write_atomic_new
        };
        write_project_file(&session, rel, &bytes, write)
    }
}

fn export_version(root: &Path, version_id: &str, destination: &Path) -> AppResult<()> {
    if is_git_repo(root) {
        git_export_version(root, version_id, destination)
    } else {
        snapshot_export_version(root, version_id, destination)
    }
}

fn write_project_file(
    session: &Session,
    rel: &RelPath,
    bytes: &[u8],
    write: impl FnOnce(&Path, &[u8]) -> std::io::Result<fs::Metadata>,
) -> AppResult<()> {
    if let Some(parent) = rel.parent() {
        let mut cursor = session.root.clone();
        for component in parent.components() {
            cursor.push(component);
            if cursor.exists() {
                let resolved = dunce::canonicalize(&cursor)?;
                if !resolved.starts_with(&session.root) {
                    return Err(AppError::new(
                        ErrorCode::OutsideProject,
                        format!("`{rel}` resolves outside the project folder"),
                    ));
                }
            } else {
                fs::create_dir(&cursor)?;
            }
        }
    }
    let target = session.resolve_entry(rel)?;
    let written = write(&target, bytes)?;
    session.note_own_write(rel, Revision::of(&written));
    Ok(())
}

fn read_labels(session: &Session) -> AppResult<VersionLabels> {
    let path = match session.resolve_existing(&RelPath::new(LABELS_PATH)?) {
        Ok(path) => path,
        Err(error) if error.code == ErrorCode::NotFound => return Ok(VersionLabels::new()),
        Err(error) => return Err(error),
    };
    let bytes = fs::read(path)?;
    serde_json::from_slice(&bytes).map_err(|error| std::io::Error::other(error).into())
}

fn resolve_version_id(root: &Path, version: &str) -> AppResult<String> {
    if is_git_repo(root) {
        valid_git_id(version)?;
        let output = run_git(
            root,
            &["rev-parse", "--verify", &format!("{version}^{{commit}}")],
        )?;
        if output.status.success() {
            return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
        }
    } else if read_manifest(root)?
        .snapshots
        .iter()
        .any(|record| record.id == version)
    {
        return Ok(version.to_owned());
    }
    Err(AppError::new(
        ErrorCode::NotFound,
        format!("unknown version `{version}`"),
    ))
}

fn record_to_version(record: SnapshotRecord) -> HistoryVersion {
    HistoryVersion {
        id: record.id,
        timestamp: record.timestamp,
        summary: record.summary,
        source: HistorySource::Snapshots,
        labels: Vec::new(),
    }
}

fn history_dir(root: &Path) -> PathBuf {
    root.join(".tinteiro").join("history")
}

fn manifest_path(root: &Path) -> PathBuf {
    history_dir(root).join("manifest.json")
}

fn blobs_dir(root: &Path) -> PathBuf {
    history_dir(root).join("blobs")
}

fn read_manifest(root: &Path) -> AppResult<SnapshotManifest> {
    let path = manifest_path(root);
    match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| AppError::new(ErrorCode::Io, error.to_string())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(SnapshotManifest::default())
        }
        Err(error) => Err(error.into()),
    }
}

fn write_manifest(root: &Path, manifest: &SnapshotManifest) -> AppResult<()> {
    fs::create_dir_all(history_dir(root))?;
    let bytes = serde_json::to_vec_pretty(manifest).map_err(std::io::Error::other)?;
    write_atomic(&manifest_path(root), &bytes)?;
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn collect_snapshot_files(
    root: &Path,
    dir: &Path,
    prefix: Option<&RelPath>,
    out: &mut BTreeMap<RelPath, String>,
) -> AppResult<()> {
    let blobs = blobs_dir(root);
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(rel) = prefix.map_or_else(|| RelPath::new(&name), |parent| parent.join(&name))
        else {
            continue;
        };
        if is_ignored(&rel) {
            continue;
        }
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            let Ok(canonical) = dunce::canonicalize(&path) else {
                continue;
            };
            if !canonical.starts_with(root) || canonical.is_dir() {
                continue;
            }
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            collect_snapshot_files(root, &path, Some(&rel), out)?;
        } else if metadata.is_file() && metadata.len() <= MAX_SNAPSHOT_BYTES {
            let bytes = fs::read(&path)?;
            let digest = sha256_hex(&bytes);
            let blob = blobs.join(&digest);
            if !blob.exists() {
                fs::create_dir_all(&blobs)?;
                write_atomic(&blob, &bytes)?;
            }
            out.insert(rel, digest);
        }
    }
    Ok(())
}

fn take_snapshot_locked(root: &Path, summary: &str) -> AppResult<Option<SnapshotRecord>> {
    let mut files = BTreeMap::new();
    collect_snapshot_files(root, root, None, &mut files)?;
    let mut manifest = read_manifest(root)?;
    if manifest
        .snapshots
        .last()
        .is_some_and(|last| last.files == files)
    {
        return Ok(None);
    }
    let timestamp = now_seconds();
    let record = SnapshotRecord {
        id: format!("s-{timestamp}-{}", manifest.snapshots.len() + 1),
        timestamp,
        summary: summary.to_owned(),
        files,
    };
    manifest.version = MANIFEST_VERSION;
    manifest.snapshots.push(record.clone());
    write_manifest(root, &manifest)?;
    Ok(Some(record))
}

fn snapshot_list(root: &Path) -> AppResult<Vec<HistoryVersion>> {
    let manifest = read_manifest(root)?;
    Ok(manifest
        .snapshots
        .into_iter()
        .rev()
        .map(record_to_version)
        .collect())
}

fn valid_blob_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

fn read_blob(root: &Path, hash: Option<&String>) -> Option<Vec<u8>> {
    let hash = hash?;
    if !valid_blob_hash(hash) {
        return None;
    }
    fs::read(blobs_dir(root).join(hash)).ok()
}

fn snapshot_diff(root: &Path, version_id: &str) -> AppResult<Vec<FileDiff>> {
    let manifest = read_manifest(root)?;
    let index = manifest
        .snapshots
        .iter()
        .position(|record| record.id == version_id)
        .ok_or_else(|| {
            AppError::new(
                ErrorCode::NotFound,
                format!("unknown snapshot `{version_id}`"),
            )
        })?;
    let empty = BTreeMap::new();
    let previous = index
        .checked_sub(1)
        .map_or(&empty, |i| &manifest.snapshots[i].files);
    let current = &manifest.snapshots[index].files;
    let diffs = changed_files(previous, current)
        .into_iter()
        .map(|path| {
            let old = read_blob(root, previous.get(&path));
            let new = read_blob(root, current.get(&path));
            line_diff(path, old.as_deref(), new.as_deref())
        })
        .collect();
    Ok(diffs)
}

fn snapshot_read_file(root: &Path, version_id: &str, rel: &RelPath) -> AppResult<Vec<u8>> {
    let manifest = read_manifest(root)?;
    let record = manifest
        .snapshots
        .iter()
        .find(|record| record.id == version_id)
        .ok_or_else(|| {
            AppError::new(
                ErrorCode::NotFound,
                format!("unknown snapshot `{version_id}`"),
            )
        })?;
    let hash = record.files.get(rel).ok_or_else(|| {
        AppError::new(
            ErrorCode::NotFound,
            format!("`{rel}` is not in snapshot `{version_id}`"),
        )
    })?;
    if !valid_blob_hash(hash) {
        return Err(AppError::new(
            ErrorCode::InvalidPath,
            "invalid snapshot blob hash",
        ));
    }
    Ok(fs::read(blobs_dir(root).join(hash))?)
}

fn run_git(root: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .stdin(Stdio::null())
        .output()
}

fn is_git_repo(root: &Path) -> bool {
    run_git(root, &["rev-parse", "--is-inside-work-tree"])
        .is_ok_and(|out| out.status.success() && out.stdout.trim_ascii() == b"true")
}

fn git_prefix(root: &Path) -> String {
    run_git(root, &["rev-parse", "--show-prefix"])
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .unwrap_or_default()
}

fn valid_git_id(id: &str) -> AppResult<()> {
    let ok = (4..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit());
    if ok {
        Ok(())
    } else {
        Err(AppError::new(
            ErrorCode::InvalidPath,
            format!("`{id}` is not a valid commit id"),
        ))
    }
}

fn git_list(root: &Path) -> AppResult<Vec<HistoryVersion>> {
    let output = run_git(
        root,
        &[
            "log",
            "-n",
            GIT_LOG_LIMIT,
            "--format=%H%x1f%ct%x1f%s",
            "--",
            ".",
        ],
    )?;
    if !output.status.success() {
        return Ok(Vec::new());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let versions = text
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\x1f');
            let id = parts.next()?.to_owned();
            let timestamp = parts.next()?.parse::<u64>().ok()?;
            let summary = parts.next()?.to_owned();
            Some(HistoryVersion {
                id,
                timestamp,
                summary,
                source: HistorySource::Git,
                labels: Vec::new(),
            })
        })
        .collect();
    Ok(versions)
}

fn git_show_bytes(root: &Path, spec: &str) -> Option<Vec<u8>> {
    let output = run_git(root, &["show", spec]).ok()?;
    output.status.success().then_some(output.stdout)
}

fn git_diff(root: &Path, version_id: &str) -> AppResult<Vec<FileDiff>> {
    valid_git_id(version_id)?;
    let prefix = git_prefix(root);
    let parent = run_git(root, &["rev-parse", "--verify", &format!("{version_id}^")])
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned());

    let output = run_git(
        root,
        &[
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "-r",
            "--root",
            "-z",
            version_id,
            "--",
            ".",
        ],
    )?;
    if !output.status.success() {
        return Err(AppError::new(
            ErrorCode::NotFound,
            format!("unknown commit `{version_id}`"),
        ));
    }

    let mut diffs = Vec::new();
    for raw in output.stdout.split(|&b| b == 0).filter(|s| !s.is_empty()) {
        let git_path = String::from_utf8_lossy(raw);
        let relative = git_path.strip_prefix(&prefix).unwrap_or(&git_path);
        let Ok(rel) = RelPath::new(relative) else {
            continue;
        };
        if is_ignored(&rel) {
            continue;
        }
        let old = parent
            .as_deref()
            .and_then(|p| git_show_bytes(root, &format!("{p}:{git_path}")));
        let new = git_show_bytes(root, &format!("{version_id}:{git_path}"));
        diffs.push(line_diff(rel, old.as_deref(), new.as_deref()));
    }
    Ok(diffs)
}

fn git_read_file(root: &Path, version_id: &str, rel: &RelPath) -> AppResult<Vec<u8>> {
    valid_git_id(version_id)?;
    let prefix = git_prefix(root);
    let spec = format!("{version_id}:{prefix}{}", rel.as_str());
    git_show_bytes(root, &spec).ok_or_else(|| {
        AppError::new(
            ErrorCode::NotFound,
            format!("`{rel}` is not in commit `{version_id}`"),
        )
    })
}

fn collect_working_hashes(
    root: &Path,
    dir: &Path,
    prefix: Option<&RelPath>,
    out: &mut BTreeMap<RelPath, String>,
) -> AppResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(rel) = prefix.map_or_else(|| RelPath::new(&name), |parent| parent.join(&name))
        else {
            continue;
        };
        if is_ignored(&rel) {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_symlink() {
            let Ok(canonical) = dunce::canonicalize(&path) else {
                continue;
            };
            if !canonical.starts_with(root) || canonical.is_dir() {
                continue;
            }
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            collect_working_hashes(root, &path, Some(&rel), out)?;
        } else if metadata.is_file() && metadata.len() <= MAX_SNAPSHOT_BYTES {
            let bytes = fs::read(&path)?;
            out.insert(rel, sha256_hex(&bytes));
        }
    }
    Ok(())
}

fn snapshot_compare(
    root: &Path,
    from_version: &str,
    to_version: Option<&str>,
) -> AppResult<Vec<FileDiff>> {
    let manifest = read_manifest(root)?;
    let from = &manifest
        .snapshots
        .iter()
        .find(|r| r.id == from_version)
        .ok_or_else(|| {
            AppError::new(
                ErrorCode::NotFound,
                format!("unknown snapshot `{from_version}`"),
            )
        })?
        .files;

    if let Some(to_id) = to_version {
        let to = &manifest
            .snapshots
            .iter()
            .find(|r| r.id == to_id)
            .ok_or_else(|| {
                AppError::new(ErrorCode::NotFound, format!("unknown snapshot `{to_id}`"))
            })?
            .files;
        return Ok(changed_files(from, to)
            .into_iter()
            .map(|path| {
                let old = read_blob(root, from.get(&path));
                let new = read_blob(root, to.get(&path));
                line_diff(path, old.as_deref(), new.as_deref())
            })
            .collect());
    }

    let mut working = BTreeMap::new();
    collect_working_hashes(root, root, None, &mut working)?;
    Ok(changed_files(from, &working)
        .into_iter()
        .map(|path| {
            let old = read_blob(root, from.get(&path));
            let new = working
                .contains_key(&path)
                .then(|| fs::read(crate::tree::path_of(root, &path)).ok())
                .flatten();
            line_diff(path, old.as_deref(), new.as_deref())
        })
        .collect())
}

fn write_export_file(dest_root: &Path, rel: &RelPath, bytes: &[u8]) -> AppResult<()> {
    let target = crate::tree::path_of(dest_root, rel);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(target, bytes)?;
    Ok(())
}

fn snapshot_export_version(root: &Path, version_id: &str, dest_root: &Path) -> AppResult<()> {
    let manifest = read_manifest(root)?;
    let record = manifest
        .snapshots
        .iter()
        .find(|r| r.id == version_id)
        .ok_or_else(|| {
            AppError::new(
                ErrorCode::NotFound,
                format!("unknown snapshot `{version_id}`"),
            )
        })?;
    for (rel, hash) in &record.files {
        if !valid_blob_hash(hash) {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "invalid snapshot blob hash",
            ));
        }
        let bytes = fs::read(blobs_dir(root).join(hash))?;
        write_export_file(dest_root, rel, &bytes)?;
    }
    Ok(())
}

fn git_compare(
    root: &Path,
    from_version: &str,
    to_version: Option<&str>,
) -> AppResult<Vec<FileDiff>> {
    valid_git_id(from_version)?;
    if let Some(to_id) = to_version {
        valid_git_id(to_id)?;
    }
    let prefix = git_prefix(root);
    let output = match to_version {
        Some(to_id) => run_git(
            root,
            &["diff", "--name-only", "-z", from_version, to_id, "--", "."],
        )?,
        None => run_git(
            root,
            &["diff", "--name-only", "-z", from_version, "--", "."],
        )?,
    };
    if !output.status.success() {
        return Err(AppError::new(
            ErrorCode::NotFound,
            format!("unable to compare `{from_version}`"),
        ));
    }

    let mut diffs = Vec::new();
    for raw in output.stdout.split(|&b| b == 0).filter(|s| !s.is_empty()) {
        let git_path = String::from_utf8_lossy(raw);
        let relative = git_path.strip_prefix(&prefix).unwrap_or(&git_path);
        let Ok(rel) = RelPath::new(relative) else {
            continue;
        };
        if is_ignored(&rel) {
            continue;
        }
        let old = git_show_bytes(root, &format!("{from_version}:{git_path}"));
        let new = match to_version {
            Some(to_id) => git_show_bytes(root, &format!("{to_id}:{git_path}")),
            None => fs::read(crate::tree::path_of(root, &rel)).ok(),
        };
        if to_version.is_none() && old.is_some() && old == new {
            continue;
        }
        diffs.push(line_diff(rel, old.as_deref(), new.as_deref()));
    }
    Ok(diffs)
}

fn git_export_version(root: &Path, version_id: &str, dest_root: &Path) -> AppResult<()> {
    valid_git_id(version_id)?;
    let prefix = git_prefix(root);
    let output = run_git(
        root,
        &["ls-tree", "-r", "-z", "--name-only", version_id, "--", "."],
    )?;
    if !output.status.success() {
        return Err(AppError::new(
            ErrorCode::NotFound,
            format!("unknown commit `{version_id}`"),
        ));
    }
    for raw in output.stdout.split(|&b| b == 0).filter(|s| !s.is_empty()) {
        let git_path = String::from_utf8_lossy(raw);
        let relative = git_path.strip_prefix(&prefix).unwrap_or(&git_path);
        let Ok(rel) = RelPath::new(relative) else {
            continue;
        };
        if is_ignored(&rel) {
            continue;
        }
        if let Some(bytes) = git_show_bytes(root, &format!("{version_id}:{git_path}")) {
            write_export_file(dest_root, &rel, &bytes)?;
        }
    }
    Ok(())
}
