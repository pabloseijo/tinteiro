//! Integration tests for the compile service. A stand-in engine covers the state machine; the
//! tests marked `#[ignore]` run the real Tectonic (`cargo test -- --ignored`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use tinteiro_app::engines::{CompileJob, Compiler};
use tinteiro_app::error::ErrorCode;
use tinteiro_app::model::{CompileEngine, CompileEvent, CompileOptions, CompileState};
use tinteiro_app::services::compile::CompileService;
use tinteiro_app::session::{Session, Sessions};
use tinteiro_core::diagnostics::{Diagnostic, Severity};
use tinteiro_core::paths::RelPath;

/// Runs a command that only waits, for as many seconds as it is told.
struct Waiter(u32);

impl Compiler for Waiter {
    fn command(&self, _job: &CompileJob) -> Command {
        let seconds = self.0;
        if cfg!(windows) {
            // `ping -n N` waits about N-1 seconds.
            let mut command = Command::new("ping");
            command.args(["-n", &(seconds + 1).to_string(), "127.0.0.1"]);
            command
        } else {
            let mut command = Command::new("sleep");
            command.arg(seconds.to_string());
            command
        }
    }

    fn parse(&self, _line: &str) -> Option<Diagnostic> {
        None
    }
}

struct Fixture {
    _sandbox: tempfile::TempDir,
    service: Arc<CompileService>,
    events: Arc<Mutex<Vec<CompileEvent>>>,
    sessions: Arc<Sessions>,
}

impl Fixture {
    /// A project at `<sandbox>/1º Cuatri/proyecto ñ` whose files are copied from `source`.
    fn new(source: Option<&Path>, fixed: Option<Arc<dyn Compiler>>) -> Self {
        let sandbox = tempfile::tempdir().unwrap();
        let root = sandbox.path().join("1º Cuatri").join("proyecto ñ");
        fs::create_dir_all(&root).unwrap();
        if let Some(source) = source {
            for entry in fs::read_dir(source).unwrap() {
                let entry = entry.unwrap();
                fs::copy(entry.path(), root.join(entry.file_name())).unwrap();
            }
        }
        let sessions = Arc::new(Sessions::default());
        let main = root
            .join("main.tex")
            .exists()
            .then(|| RelPath::new("main.tex").unwrap());
        sessions.insert(Arc::new(Session::new(
            "p".into(),
            dunce::canonicalize(root).unwrap(),
            main,
        )));
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = {
            let events = events.clone();
            Arc::new(move |event| events.lock().unwrap().push(event))
        };
        let service =
            CompileService::new(sessions.clone(), sandbox.path().join("builds"), sink, fixed);
        Self {
            _sandbox: sandbox,
            service,
            events,
            sessions,
        }
    }

    fn states(&self) -> Vec<CompileState> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter_map(|event| match event {
                CompileEvent::State(state) => Some(state.state),
                _ => None,
            })
            .collect()
    }

    fn diagnostics(&self) -> Vec<Diagnostic> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .flat_map(|event| match event {
                CompileEvent::Diagnostics(found) => found.items.clone(),
                _ => Vec::new(),
            })
            .collect()
    }

    fn wait_for_states(&self, wanted: usize) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while self.states().len() < wanted {
            assert!(
                Instant::now() < deadline,
                "states so far: {:?}",
                self.states()
            );
            sleep(Duration::from_millis(20));
        }
    }
}

fn project(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/projects")
        .join(name)
}

#[test]
fn a_project_without_a_main_file_cannot_compile() {
    let fixture = Fixture::new(None, Some(Arc::new(Waiter(1))));
    let error = fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::NoMainFile);
}

#[test]
fn a_missing_engine_is_reported_before_anything_starts() {
    let fixture = Fixture::new(Some(&project("minimal")), None);
    let options = CompileOptions {
        engine_path: Some("/definitely/not/here/tectonic".into()),
        ..CompileOptions::default()
    };
    let error = fixture.service.compile("p", options).unwrap_err();
    assert_eq!(error.code, ErrorCode::EngineMissing);
    assert!(fixture.states().is_empty());
}

#[test]
fn cancelling_ends_the_run_at_once() {
    let fixture = Fixture::new(Some(&project("minimal")), Some(Arc::new(Waiter(30))));
    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(1);
    let started = Instant::now();
    fixture.service.cancel("p");
    fixture.wait_for_states(2);
    assert_eq!(
        fixture.states(),
        [CompileState::Running, CompileState::Cancelled]
    );
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn requests_during_a_run_collapse_into_one_repeat() {
    let fixture = Fixture::new(Some(&project("minimal")), Some(Arc::new(Waiter(1))));
    let first = fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    for _ in 0..3 {
        let again = fixture
            .service
            .compile("p", CompileOptions::default())
            .unwrap();
        assert_eq!(again, first);
    }
    fixture.wait_for_states(4);
    sleep(Duration::from_millis(300));
    // The stand-in writes no PDF, so each run fails. Two runs, not four.
    assert_eq!(
        fixture.states(),
        [
            CompileState::Running,
            CompileState::Failed,
            CompileState::Running,
            CompileState::Failed
        ]
    );
}

#[test]
fn cancelling_drops_the_waiting_repeat() {
    let fixture = Fixture::new(Some(&project("minimal")), Some(Arc::new(Waiter(30))));
    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(1);
    fixture.service.cancel("p");
    fixture.wait_for_states(2);
    sleep(Duration::from_millis(500));
    assert_eq!(
        fixture.states(),
        [CompileState::Running, CompileState::Cancelled]
    );
}

#[test]
#[ignore = "needs tectonic and, the first time, a network"]
fn tectonic_reports_the_errors_of_the_errors_project() {
    let fixture = Fixture::new(Some(&project("errors")), None);
    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);
    assert_eq!(
        fixture.states(),
        [CompileState::Running, CompileState::Failed]
    );
    let found = fixture.diagnostics();
    assert!(
        found.iter().any(|d| d.severity == Severity::Error
            && d.file == RelPath::new("main.tex").ok()
            && d.line == Some(4)
            && d.message.contains("Undefined control sequence")),
        "{found:?}"
    );
}

#[test]
#[ignore = "needs tectonic and, the first time, a network"]
fn tectonic_compiles_a_project_in_a_folder_with_spaces_and_accents() {
    let fixture = Fixture::new(Some(&project("minimal")), None);
    let id = fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);
    assert_eq!(
        fixture.states(),
        [CompileState::Running, CompileState::Succeeded]
    );
    assert!(
        fixture
            .service
            .read_pdf("p", id)
            .unwrap()
            .starts_with(b"%PDF")
    );
}

#[test]
fn the_pdf_is_missing_until_a_build_leaves_one() {
    let fixture = Fixture::new(Some(&project("minimal")), None);
    let error = fixture.service.read_pdf("p", 1).unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

/// Writes before the child exits, so a held run has a PDF that must remain unpublished.
struct Writer {
    runs: AtomicU32,
    delay: u32,
}

impl Compiler for Writer {
    fn command(&self, job: &CompileJob) -> Command {
        let stem = job.main.file_name().trim_end_matches(".tex");
        let run = self.runs.fetch_add(1, Ordering::Relaxed) + 1;
        fs::write(
            job.out_dir.join(format!("{stem}.pdf")),
            format!("{}:{run}", job.main),
        )
        .unwrap();
        Waiter(self.delay).command(job)
    }

    fn parse(&self, _line: &str) -> Option<Diagnostic> {
        None
    }
}

#[test]
fn changing_the_main_file_does_not_change_the_published_pdf() {
    let fixture = Fixture::new(
        Some(&project("minimal")),
        Some(Arc::new(Writer {
            runs: AtomicU32::new(0),
            delay: 0,
        })),
    );
    let id = fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);
    fixture
        .sessions
        .get("p")
        .unwrap()
        .set_main_file(Some(RelPath::new("other.tex").unwrap()));
    assert_eq!(fixture.service.read_pdf("p", id).unwrap(), b"main.tex:1");
}

#[test]
fn a_rerun_cannot_replace_the_pdf_until_it_succeeds() {
    let fixture = Fixture::new(
        Some(&project("minimal")),
        Some(Arc::new(Writer {
            runs: AtomicU32::new(0),
            delay: 2,
        })),
    );
    let first = fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    assert_eq!(
        fixture
            .service
            .compile("p", CompileOptions::default())
            .unwrap(),
        first
    );
    fixture.wait_for_states(3);
    assert_eq!(fixture.service.read_pdf("p", first).unwrap(), b"main.tex:1");
    assert_eq!(
        fixture.service.read_pdf("p", first + 1).unwrap_err().code,
        ErrorCode::NotFound
    );
    fixture.service.cancel("p");
    fixture.wait_for_states(4);
    assert_eq!(fixture.states()[3], CompileState::Cancelled);
    assert_eq!(fixture.service.read_pdf("p", first).unwrap(), b"main.tex:1");
}

#[cfg(windows)]
#[test]
fn reading_the_pdf_does_not_leave_an_open_handle() {
    use std::os::windows::fs::OpenOptionsExt;

    let fixture = Fixture::new(
        Some(&project("minimal")),
        Some(Arc::new(Writer {
            runs: AtomicU32::new(0),
            delay: 0,
        })),
    );
    let id = fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);
    assert_eq!(fixture.service.read_pdf("p", id).unwrap(), b"main.tex:1");
    let run = fs::read_dir(fixture._sandbox.path().join("builds/p"))
        .unwrap()
        .filter_map(Result::ok)
        .find(|entry| entry.file_name().to_string_lossy().starts_with("run-"))
        .unwrap();
    fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(run.path().join("main.pdf"))
        .unwrap();
}

#[test]
fn tectonic_reuses_warm_workspace_until_scratch_rebuild() {
    struct Recorder {
        out_dirs: Mutex<Vec<PathBuf>>,
    }
    impl Compiler for Recorder {
        fn command(&self, job: &CompileJob) -> Command {
            self.out_dirs.lock().unwrap().push(job.out_dir.clone());
            fs::write(job.out_dir.join("main.pdf"), b"ok").unwrap();
            if cfg!(windows) {
                let mut command = Command::new("cmd");
                command.args(["/C", "exit", "0"]);
                command
            } else {
                Command::new("true")
            }
        }
        fn parse(&self, _line: &str) -> Option<Diagnostic> {
            None
        }
    }

    let recorder = Arc::new(Recorder {
        out_dirs: Mutex::new(Vec::new()),
    });
    let fixture = Fixture::new(Some(&project("minimal")), Some(recorder.clone()));

    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);

    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(4);

    fixture
        .service
        .compile(
            "p",
            CompileOptions {
                scratch: true,
                ..CompileOptions::default()
            },
        )
        .unwrap();
    fixture.wait_for_states(6);

    let dirs = recorder.out_dirs.lock().unwrap();
    assert_eq!(dirs.len(), 3);
    assert_eq!(
        dirs[0], dirs[1],
        "consecutive Tectonic compiles should reuse the warm workspace"
    );
    assert_ne!(
        dirs[1], dirs[2],
        "scratch rebuild must create a fresh workspace"
    );
}

#[test]
fn fasttex_compiles_project_in_memory_without_external_engine() {
    let fixture = Fixture::new(Some(&project("minimal")), None);
    let id = fixture
        .service
        .compile(
            "p",
            CompileOptions {
                engine: CompileEngine::FastTex,
                ..CompileOptions::default()
            },
        )
        .unwrap();
    fixture.wait_for_states(2);
    assert_eq!(
        fixture.states(),
        vec![CompileState::Running, CompileState::Succeeded]
    );
    let pdf = fixture.service.read_pdf("p", id).unwrap();
    assert!(pdf.starts_with(b"%PDF-1.7"));
}

#[test]
#[ignore = "needs tectonic and, the first time, a network"]
fn an_unclosed_table_links_to_the_included_source_and_excerpt() {
    let fixture = Fixture::new(None, None);
    let session = fixture.sessions.get("p").unwrap();
    fs::write(
        session.root.join("main.tex"),
        "\\documentclass{article}\n\\begin{document}\n\\input{part}\n\\end{document}\n",
    )
    .unwrap();
    fs::write(
        session.root.join("part.tex"),
        "Text.\n\\begin{table}\nTest.\n",
    )
    .unwrap();
    session.set_main_file(Some(RelPath::new("main.tex").unwrap()));

    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);
    assert_eq!(fixture.states()[1], CompileState::Failed);
    assert!(
        fixture.diagnostics().iter().any(|item| {
            item.severity == Severity::Error
                && item.file == RelPath::new("part.tex").ok()
                && item.line == Some(2)
                && item.excerpt.as_deref() == Some(r"\begin{table}")
        }),
        "{:?}",
        fixture.diagnostics()
    );
}

#[test]
#[ignore = "needs texlive with latexmk, pdfLaTeX, XeLaTeX and LuaLaTeX on PATH"]
fn latexmk_builds_and_maps_errors_with_all_three_engines() {
    for engine in [
        CompileEngine::PdfLaTeX,
        CompileEngine::XeLaTeX,
        CompileEngine::LuaLaTeX,
    ] {
        let fixture = Fixture::new(None, None);
        let session = fixture.sessions.get("p").unwrap();
        fs::write(
            session.root.join(".latexmkrc"),
            "die 'project configuration must not run';\n",
        )
        .unwrap();
        let included = RelPath::new("chapters/section.tex").unwrap();
        fs::create_dir(session.root.join("chapters")).unwrap();
        let chapter = session.root.join("chapters/section.tex");
        fs::write(
            session.root.join("main.tex"),
            "\\documentclass{article}\n\\begin{document}\n\\include{chapters/section}\n\\end{document}\n",
        )
        .unwrap();
        fs::write(&chapter, "Some text in the included file.\n").unwrap();
        let main = RelPath::new("main.tex").unwrap();
        session.set_main_file(Some(main));
        let options = CompileOptions {
            engine,
            ..CompileOptions::default()
        };
        let successful = fixture.service.compile("p", options.clone()).unwrap();
        fixture.wait_for_states(2);
        assert_eq!(
            fixture.states()[1],
            CompileState::Succeeded,
            "{engine:?} {:?}",
            fixture.diagnostics()
        );
        let pdf = fixture.service.read_pdf("p", successful).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
        assert!(
            fixture
                .diagnostics()
                .iter()
                .all(|d| d.severity != Severity::Error)
        );
        assert!(
            !fixture
                .service
                .synctex_forward("p", successful, &included, 1)
                .is_empty(),
            "no SyncTeX anchors for {engine:?}"
        );

        let draft = fixture
            .service
            .compile(
                "p",
                CompileOptions {
                    draft: true,
                    ..options.clone()
                },
            )
            .unwrap();
        fixture.wait_for_states(4);
        assert_eq!(
            fixture.states()[3],
            CompileState::Checked,
            "{engine:?} {:?}",
            fixture.diagnostics()
        );
        assert!(fixture.service.read_pdf("p", draft).is_err());
        assert_eq!(fixture.service.read_pdf("p", successful).unwrap(), pdf);

        fs::write(&chapter, "Some text.\n\\UnknownFirst\n\\UnknownSecond\n").unwrap();
        fixture
            .service
            .compile(
                "p",
                CompileOptions {
                    halt_on_error: false,
                    scratch: true,
                    ..options
                },
            )
            .unwrap();
        fixture.wait_for_states(6);
        assert_eq!(fixture.states()[5], CompileState::Failed);
        let found = fixture.diagnostics();
        for line in [2, 3] {
            assert!(
                found.iter().any(|d| d.severity == Severity::Error
                    && d.file.as_ref() == Some(&included)
                    && d.line == Some(line)),
                "{engine:?} {found:?}"
            );
        }
        assert_eq!(fixture.service.read_pdf("p", successful).unwrap(), pdf);
    }
}

#[test]
#[ignore = "needs tectonic and, the first time, a network"]
fn tectonic_checks_a_draft_and_can_collect_more_than_one_error() {
    let fixture = Fixture::new(Some(&project("minimal")), None);
    let first = fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);
    let pdf = fixture.service.read_pdf("p", first).unwrap();
    fixture
        .service
        .compile(
            "p",
            CompileOptions {
                draft: true,
                ..CompileOptions::default()
            },
        )
        .unwrap();
    fixture.wait_for_states(4);
    assert_eq!(fixture.states()[3], CompileState::Checked);
    let session = fixture.sessions.get("p").unwrap();
    fs::write(session.root.join("main.tex"), "\\documentclass{article}\n\\begin{document}\n\\FirstUndefined\n\\SecondUndefined\nText.\n\\end{document}\n").unwrap();
    fixture
        .service
        .compile(
            "p",
            CompileOptions {
                halt_on_error: false,
                ..CompileOptions::default()
            },
        )
        .unwrap();
    fixture.wait_for_states(6);
    assert_eq!(fixture.states()[5], CompileState::Failed);
    let found = fixture.diagnostics();
    for line in [3, 4] {
        assert!(
            found
                .iter()
                .any(|d| d.severity == Severity::Error && d.line == Some(line)),
            "{found:?}"
        );
    }
    assert_eq!(fixture.service.read_pdf("p", first).unwrap(), pdf);
}

#[test]
fn a_queued_scratch_request_keeps_the_latest_compile_options() {
    #[derive(Default)]
    struct Recording(Mutex<Vec<(std::path::PathBuf, bool)>>);
    impl Compiler for Recording {
        fn command(&self, job: &CompileJob) -> Command {
            self.0
                .lock()
                .unwrap()
                .push((job.out_dir.clone(), job.halt_on_error));
            fs::write(job.out_dir.join("main.pdf"), "old PDF").unwrap();
            Waiter(1).command(job)
        }
        fn parse(&self, _: &str) -> Option<Diagnostic> {
            None
        }
    }
    let compiler = Arc::new(Recording::default());
    let fixture = Fixture::new(Some(&project("minimal")), Some(compiler.clone()));
    let options = CompileOptions {
        engine: CompileEngine::PdfLaTeX,
        ..CompileOptions::default()
    };
    let first = fixture.service.compile("p", options.clone()).unwrap();
    fixture
        .service
        .compile(
            "p",
            CompileOptions {
                scratch: true,
                ..options.clone()
            },
        )
        .unwrap();
    fixture
        .service
        .compile(
            "p",
            CompileOptions {
                halt_on_error: false,
                ..options
            },
        )
        .unwrap();
    fixture.wait_for_states(3);
    assert_eq!(fixture.service.read_pdf("p", first).unwrap(), b"old PDF");
    fixture.wait_for_states(4);
    let calls = compiler.0.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_ne!(calls[0].0, calls[1].0);
    assert!(!calls[1].1);
}

#[test]
fn the_files_compiled_with_the_pdf_can_be_exported() {
    struct Bibliography;
    impl Compiler for Bibliography {
        fn command(&self, job: &CompileJob) -> Command {
            fs::write(job.out_dir.join("main.pdf"), b"pdf").unwrap();
            fs::write(job.out_dir.join("main.bbl"), b"references").unwrap();
            Waiter(0).command(job)
        }
        fn parse(&self, _line: &str) -> Option<Diagnostic> {
            None
        }
    }

    let fixture = Fixture::new(Some(&project("minimal")), Some(Arc::new(Bibliography)));
    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);

    let destination = fixture._sandbox.path().join("output.zip");
    fixture
        .service
        .export_outputs("p", 1, &destination)
        .unwrap();

    let mut archive = zip::ZipArchive::new(fs::File::open(&destination).unwrap()).unwrap();
    assert!(archive.by_name("main.bbl").is_ok());
    assert!(archive.by_name("main.pdf").is_ok());
}
