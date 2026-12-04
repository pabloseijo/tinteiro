//! Integration tests for `HistoryService` in both local snapshot mode and git mode.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use tempfile::TempDir;
use tinteiro_app::error::ErrorCode;
use tinteiro_app::services::history::HistoryService;
use tinteiro_app::session::{Session, Sessions};
use tinteiro_core::history::{DiffLineKind, HistorySource};
use tinteiro_core::paths::RelPath;

struct Fixture {
    _sandbox: TempDir,
    root: PathBuf,
    service: HistoryService,
}

impl Fixture {
    fn new() -> Self {
        let sandbox = tempfile::tempdir().unwrap();
        let root = sandbox.path().join("1º Cuatri").join("proyecto ñ");
        fs::create_dir_all(&root).unwrap();
        let canonical = dunce::canonicalize(&root).unwrap();
        let sessions = Arc::new(Sessions::default());
        sessions.insert(Arc::new(Session::new("p".into(), canonical.clone(), None)));
        Self {
            _sandbox: sandbox,
            root: canonical,
            service: HistoryService::new(sessions),
        }
    }

    fn write(&self, rel: &str, text: &str) {
        let path = self.root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, text).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.root.join(rel)).unwrap()
    }
}

fn rel(path: &str) -> RelPath {
    RelPath::new(path).unwrap()
}

fn git(root: &std::path::Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .status()
        .expect("git must be installed for git history tests");
    assert!(status.success(), "git {args:?} failed");
}

#[test]
fn snapshots_diff_and_save_current_state_before_restore() {
    let fx = Fixture::new();
    fx.write("main.tex", "line 1\nversion one\n");
    let first = fx.service.snapshot("p", "First").unwrap().unwrap();
    assert_eq!(first.source, HistorySource::Snapshots);
    assert!(fx.service.snapshot("p", "Duplicate").unwrap().is_none());

    fx.write("main.tex", "line 1\nversion two\n");
    let second = fx.service.snapshot("p", "Second").unwrap().unwrap();

    let versions = fx.service.list("p").unwrap();
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0].id, second.id);
    assert_eq!(versions[1].id, first.id);

    let diffs = fx.service.diff("p", &second.id).unwrap();
    assert_eq!(diffs.len(), 1);
    assert_eq!(diffs[0].path, rel("main.tex"));
    assert!(
        diffs[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Removed && l.text == "version one")
    );
    assert!(
        diffs[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Added && l.text == "version two")
    );

    // Modify again without snapshotting; restoring `first` must save this state first.
    fx.write("main.tex", "line 1\nversion three\n");
    fx.service
        .restore("p", &first.id, &rel("main.tex"))
        .unwrap();
    assert_eq!(fx.read("main.tex"), "line 1\nversion one\n");

    let after = fx.service.list("p").unwrap();
    assert_eq!(after.len(), 3);
    assert_eq!(after[0].summary, "Before restore");

    // Restoring the pre-restore snapshot brings back version three.
    fx.service
        .restore("p", &after[0].id, &rel("main.tex"))
        .unwrap();
    assert_eq!(fx.read("main.tex"), "line 1\nversion three\n");
}

#[test]
fn git_mode_lists_commits_diffs_and_restores_files() {
    let fx = Fixture::new();
    git(&fx.root, &["init"]);
    git(&fx.root, &["config", "user.name", "Test"]);
    git(&fx.root, &["config", "user.email", "test@example.com"]);

    fx.write("main.tex", "hello\nfirst commit\n");
    git(&fx.root, &["add", "main.tex"]);
    git(&fx.root, &["commit", "-m", "Initial"]);

    fx.write("main.tex", "hello\nsecond commit\n");
    git(&fx.root, &["add", "main.tex"]);
    git(&fx.root, &["commit", "-m", "Update"]);

    let versions = fx.service.list("p").unwrap();
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0].source, HistorySource::Git);
    assert_eq!(versions[0].summary, "Update");
    assert_eq!(versions[1].summary, "Initial");

    let diffs = fx.service.diff("p", &versions[0].id).unwrap();
    assert_eq!(diffs.len(), 1);
    assert!(
        diffs[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Removed && l.text == "first commit")
    );
    assert!(
        diffs[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Added && l.text == "second commit")
    );

    fx.service
        .restore("p", &versions[1].id, &rel("main.tex"))
        .unwrap();
    assert_eq!(fx.read("main.tex"), "hello\nfirst commit\n");

    let bad = fx.service.diff("p", "--not-a-hash").unwrap_err();
    assert_eq!(bad.code, ErrorCode::InvalidPath);
}
