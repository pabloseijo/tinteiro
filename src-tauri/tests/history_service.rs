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
    sandbox: TempDir,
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
        let builds = sandbox.path().join("builds");
        Self {
            sandbox,
            root: canonical,
            service: HistoryService::new(sessions, builds),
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

    fn reopen_history(&self) -> HistoryService {
        let sessions = Arc::new(Sessions::default());
        sessions.insert(Arc::new(Session::new("p".into(), self.root.clone(), None)));
        HistoryService::new(sessions, self.sandbox.path().join("builds"))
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
fn exports_selected_snapshot_or_commit_as_a_source_zip() {
    for use_git in [false, true] {
        let fx = Fixture::new();
        if use_git {
            git(&fx.root, &["init"]);
            git(&fx.root, &["config", "user.name", "Test"]);
            git(&fx.root, &["config", "user.email", "test@example.com"]);
        }
        fx.write("main.tex", "historical source");
        fx.write("capítulos/niñez.tex", "historical chapter");
        fs::write(fx.root.join("image.png"), [0_u8, 255, 13, 10]).unwrap();
        if use_git {
            git(&fx.root, &["add", "."]);
            git(&fx.root, &["commit", "-m", "Original"]);
        } else {
            fx.service.snapshot("p", "Original").unwrap().unwrap();
        }
        let version = fx.service.list("p").unwrap().remove(0);
        fx.write("main.tex", "working source");
        fs::remove_file(fx.root.join("capítulos/niñez.tex")).unwrap();
        fx.write("new.tex", "only in the working tree");

        let zip = fx.sandbox.path().join("version.zip");
        let unpacked = fx.sandbox.path().join("unpacked");
        fx.service.export_zip("p", &version.id, &zip).unwrap();
        tinteiro_app::services::archive::import_zip(&zip, &unpacked).unwrap();

        assert_eq!(
            fs::read_to_string(unpacked.join("main.tex")).unwrap(),
            "historical source"
        );
        assert_eq!(
            fs::read_to_string(unpacked.join("capítulos/niñez.tex")).unwrap(),
            "historical chapter"
        );
        assert_eq!(
            fs::read(unpacked.join("image.png")).unwrap(),
            [0, 255, 13, 10]
        );
        assert!(!unpacked.join("new.tex").exists());
        assert!(!unpacked.join(".tinteiro").exists());
        assert!(!unpacked.join(".git").exists());
        assert_eq!(fx.read("main.tex"), "working source");

        let original_zip = fs::read(&zip).unwrap();
        let missing = "0000000000000000000000000000000000000000";
        assert_eq!(
            fx.service.export_zip("p", missing, &zip).unwrap_err().code,
            ErrorCode::NotFound
        );
        assert_eq!(fs::read(&zip).unwrap(), original_zip);
    }
}

#[test]
fn labels_existing_versions_without_changing_their_content_or_summary() {
    for use_git in [false, true] {
        let fx = Fixture::new();
        fx.write("main.tex", "original source");
        if use_git {
            git(&fx.root, &["init"]);
            git(&fx.root, &["config", "user.name", "Test"]);
            git(&fx.root, &["config", "user.email", "test@example.com"]);
            git(&fx.root, &["add", "main.tex"]);
            git(&fx.root, &["commit", "-m", "Original"]);
        } else {
            fx.service.snapshot("p", "Original").unwrap().unwrap();
        }
        let original = fx.service.list("p").unwrap().remove(0);
        assert!(original.labels.is_empty());
        fx.service
            .set_label("p", &original.id, " Envío ", true)
            .unwrap();
        fx.service
            .set_label("p", &original.id, "Envío", true)
            .unwrap();
        fx.service
            .set_label("p", &original.id, "Reviewed", true)
            .unwrap();
        let labelled = fx.service.list("p").unwrap().remove(0);
        assert_eq!(labelled.id, original.id);
        assert_eq!(labelled.summary, original.summary);
        assert_eq!(labelled.timestamp, original.timestamp);
        assert_eq!(labelled.labels, ["Envío", "Reviewed"]);

        assert_eq!(
            fx.service
                .set_label("p", &original.id, " ", true)
                .unwrap_err()
                .code,
            ErrorCode::InvalidPath
        );
        assert_eq!(
            fx.service
                .set_label(
                    "p",
                    "0000000000000000000000000000000000000000",
                    "Other",
                    true
                )
                .unwrap_err()
                .code,
            ErrorCode::NotFound
        );
        fx.service
            .set_label("p", &original.id, "Envío", false)
            .unwrap();
        assert_eq!(fx.service.list("p").unwrap()[0].labels, ["Reviewed"]);
        fx.service
            .set_label("p", &original.id, "Reviewed", false)
            .unwrap();
        assert!(fx.service.list("p").unwrap()[0].labels.is_empty());
        assert_eq!(fx.read("main.tex"), "original source");
    }
}

#[test]
fn restores_deleted_files_from_snapshots_and_git() {
    for use_git in [false, true] {
        let fx = Fixture::new();
        let source = rel("chapters/old.tex");
        let figure = rel("figures/old.png");
        fx.write("main.tex", "working copy");
        fx.write(source.as_str(), "historical chapter");
        fs::create_dir(fx.root.join("figures")).unwrap();
        let binary = [0, 255, 13, 10];
        fs::write(fx.root.join(figure.as_str()), binary).unwrap();
        if use_git {
            git(&fx.root, &["init"]);
            git(&fx.root, &["config", "user.name", "Test"]);
            git(&fx.root, &["config", "user.email", "test@example.com"]);
            git(&fx.root, &["add", "."]);
            git(&fx.root, &["commit", "-m", "Original"]);
        } else {
            fx.service.snapshot("p", "Original").unwrap().unwrap();
        }
        let original = fx.service.list("p").unwrap().remove(0);
        fs::remove_file(fx.root.join(source.as_str())).unwrap();
        fs::remove_dir(fx.root.join("chapters")).unwrap();
        fs::remove_file(fx.root.join(figure.as_str())).unwrap();
        if use_git {
            git(&fx.root, &["add", "-u"]);
            git(&fx.root, &["commit", "-m", "Delete source and figure"]);
        } else {
            fx.service
                .snapshot("p", "Delete source and figure")
                .unwrap()
                .unwrap();
        }
        let deletion = fx.service.list("p").unwrap().remove(0);
        for changes in [
            fx.service.diff("p", &deletion.id).unwrap(),
            fx.service
                .compare("p", &original.id, Some(&deletion.id))
                .unwrap(),
            fx.service.compare("p", &original.id, None).unwrap(),
        ] {
            assert_eq!(changes.len(), 2);
            assert!(changes.iter().all(|change| change.removed && !change.added));
            let image = changes.iter().find(|change| change.path == figure).unwrap();
            assert!(image.lines.is_empty());
        }

        assert_eq!(
            fx.service
                .recover("p", &deletion.id, &source)
                .unwrap_err()
                .code,
            ErrorCode::NotFound
        );
        fx.service.recover("p", &original.id, &source).unwrap();
        fx.service.recover("p", &original.id, &figure).unwrap();
        assert_eq!(fx.read(source.as_str()), "historical chapter");
        assert_eq!(fs::read(fx.root.join(figure.as_str())).unwrap(), binary);
        assert!(
            fx.service
                .compare("p", &original.id, None)
                .unwrap()
                .is_empty()
        );

        fx.write(source.as_str(), "recreated separately");
        assert_eq!(
            fx.service
                .recover("p", &original.id, &source)
                .unwrap_err()
                .code,
            ErrorCode::AlreadyExists
        );
        assert_eq!(fx.read(source.as_str()), "recreated separately");
    }
}

#[test]
fn restores_a_project_and_undoes_it_after_reopening_in_both_history_modes() {
    for use_git in [false, true] {
        let fx = Fixture::new();
        let main = rel("main.tex");
        let old = rel("chapters/old.tex");
        let new = rel("chapters/new.tex");
        fx.write(main.as_str(), "original main");
        fx.write(old.as_str(), "original chapter");
        fx.write(".tinteiro/local-settings", "keep metadata");
        if use_git {
            git(&fx.root, &["init"]);
            git(&fx.root, &["config", "user.name", "Test"]);
            git(&fx.root, &["config", "user.email", "test@example.com"]);
            git(&fx.root, &["add", "--", "main.tex", "chapters"]);
            git(&fx.root, &["commit", "-m", "Original"]);
        } else {
            fx.service.snapshot("p", "Original").unwrap().unwrap();
        }
        let original = fx.service.list("p").unwrap()[0].id.clone();
        fx.write(main.as_str(), "working main");
        fs::remove_file(fx.root.join(old.as_str())).unwrap();
        fx.write(new.as_str(), "new chapter");
        if use_git {
            git(&fx.root, &["add", "--", "main.tex", "chapters"]);
            git(&fx.root, &["commit", "-m", "Current"]);
            fx.write("untracked.tex", "keep untracked");
        }

        assert_eq!(
            fx.service
                .restore_project("p", Some(&original), std::slice::from_ref(&main))
                .unwrap_err()
                .message_key,
            "history.projectRestoreUnsaved"
        );
        assert!(!fx.service.has_restore_point("p").unwrap());
        assert_eq!(fx.read(main.as_str()), "working main");
        assert_eq!(fx.read(new.as_str()), "new chapter");
        assert!(!fx.root.join(old.as_str()).exists());

        let changed = fx
            .service
            .restore_project("p", Some(&original), &[])
            .unwrap();
        assert_eq!(changed.len(), 3);
        assert_eq!(fx.read(main.as_str()), "original main");
        assert_eq!(fx.read(old.as_str()), "original chapter");
        assert!(!fx.root.join(new.as_str()).exists());
        assert_eq!(fx.read(".tinteiro/local-settings"), "keep metadata");
        if use_git {
            assert_eq!(fx.read("untracked.tex"), "keep untracked");
            let head = Command::new("git")
                .arg("-C")
                .arg(&fx.root)
                .args(["log", "-1", "--format=%s"])
                .output()
                .unwrap();
            assert_eq!(String::from_utf8_lossy(&head.stdout).trim(), "Current");
        }

        let reopened = fx.reopen_history();
        assert!(reopened.has_restore_point("p").unwrap());
        fx.write(main.as_str(), "edited after restore");
        assert_eq!(
            reopened
                .restore_project("p", None, &[])
                .unwrap_err()
                .message_key,
            "history.projectRestoreConflict"
        );
        assert_eq!(fx.read(old.as_str()), "original chapter");
        assert!(!fx.root.join(new.as_str()).exists());

        // A recovery point can also undo an interrupted restore with a mix of old and new files.
        fx.write(main.as_str(), "working main");
        assert_eq!(reopened.restore_project("p", None, &[]).unwrap().len(), 2);
        assert!(!reopened.has_restore_point("p").unwrap());
        assert_eq!(fx.read(main.as_str()), "working main");
        assert_eq!(fx.read(new.as_str()), "new chapter");
        assert!(!fx.root.join(old.as_str()).exists());
    }
}

#[test]
fn whole_restore_in_a_git_subproject_preserves_its_siblings() {
    let fx = Fixture::new();
    let subproject = fx.root.join("paper");
    git(&fx.root, &["init"]);
    git(&fx.root, &["config", "user.name", "Test"]);
    git(&fx.root, &["config", "user.email", "test@example.com"]);
    fx.write("paper/main.tex", "old project");
    fx.write("outside.tex", "outside original");
    git(&fx.root, &["add", "."]);
    git(&fx.root, &["commit", "-m", "Original"]);
    let sessions = Arc::new(Sessions::default());
    sessions.insert(Arc::new(Session::new(
        "sub".into(),
        dunce::canonicalize(subproject).unwrap(),
        None,
    )));
    let service = HistoryService::new(sessions, fx.sandbox.path().join("builds"));
    let original = service.list("sub").unwrap()[0].id.clone();
    fx.write("paper/main.tex", "new project");
    fx.write("outside.tex", "outside current");
    git(&fx.root, &["add", "."]);
    git(&fx.root, &["commit", "-m", "Current"]);
    assert_eq!(
        service
            .restore_project("sub", Some(&original), &[])
            .unwrap(),
        [rel("main.tex")]
    );
    assert_eq!(fx.read("paper/main.tex"), "old project");
    assert_eq!(fx.read("outside.tex"), "outside current");
    service.restore_project("sub", None, &[]).unwrap();
    assert_eq!(fx.read("paper/main.tex"), "new project");
    assert_eq!(fx.read("outside.tex"), "outside current");
}

#[test]
fn whole_restore_rejects_a_directory_collision_before_changing_files() {
    let fx = Fixture::new();
    fx.write("a.tex", "old chapter");
    fx.write("z.tex", "old source");
    let old = fx.service.snapshot("p", "Old").unwrap().unwrap();
    fx.write("a.tex", "current chapter");
    fs::remove_file(fx.root.join("z.tex")).unwrap();
    fx.write("z.tex/note.tex", "current directory");
    assert_eq!(
        fx.service
            .restore_project("p", Some(&old.id), &[])
            .unwrap_err()
            .message_key,
        "history.projectRestorePath"
    );
    assert!(!fx.service.has_restore_point("p").unwrap());
    assert_eq!(fx.read("a.tex"), "current chapter");
    assert_eq!(fx.read("z.tex/note.tex"), "current directory");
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

#[test]
fn compares_two_versions_and_working_tree_in_both_modes() {
    // Snapshot mode
    let fx = Fixture::new();
    fx.write("main.tex", "a\nv1\n");
    let v1 = fx.service.snapshot("p", "v1").unwrap().unwrap();
    fx.write("main.tex", "a\nv2\n");
    let v2 = fx.service.snapshot("p", "v2").unwrap().unwrap();
    fx.write("main.tex", "a\nv3\n");

    let between = fx.service.compare("p", &v1.id, Some(&v2.id)).unwrap();
    assert_eq!(between.len(), 1);
    assert!(
        between[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Added && l.text == "v2")
    );

    let vs_work = fx.service.compare("p", &v1.id, None).unwrap();
    assert_eq!(vs_work.len(), 1);
    assert!(
        vs_work[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Added && l.text == "v3")
    );

    // Git mode
    let gfx = Fixture::new();
    git(&gfx.root, &["init"]);
    git(&gfx.root, &["config", "user.name", "Test"]);
    git(&gfx.root, &["config", "user.email", "test@example.com"]);
    gfx.write("main.tex", "x\nc1\n");
    git(&gfx.root, &["add", "main.tex"]);
    git(&gfx.root, &["commit", "-m", "c1"]);
    gfx.write("main.tex", "x\nc2\n");
    git(&gfx.root, &["add", "main.tex"]);
    git(&gfx.root, &["commit", "-m", "c2"]);
    gfx.write("main.tex", "x\nc3\n");

    let commits = gfx.service.list("p").unwrap();
    let git_between = gfx
        .service
        .compare("p", &commits[1].id, Some(&commits[0].id))
        .unwrap();
    assert_eq!(git_between.len(), 1);
    assert!(
        git_between[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Added && l.text == "c2")
    );

    let git_work = gfx.service.compare("p", &commits[1].id, None).unwrap();
    assert_eq!(git_work.len(), 1);
    assert!(
        git_work[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Added && l.text == "c3")
    );
}
