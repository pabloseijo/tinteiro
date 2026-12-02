//! Integration tests for the compile service. A stand-in engine covers the state machine; the
//! tests marked `#[ignore]` run the real Tectonic (`cargo test -- --ignored`).

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use tinteiro_app::engines::{CompileJob, Compiler};
use tinteiro_app::error::ErrorCode;
use tinteiro_app::model::{CompileEvent, CompileOptions, CompileState};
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
        sessions.insert(Arc::new(Session::new("p".into(), root, main)));
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = {
            let events = events.clone();
            Arc::new(move |event| events.lock().unwrap().push(event))
        };
        let service = CompileService::new(sessions, sandbox.path().join("builds"), sink, fixed);
        Self {
            _sandbox: sandbox,
            service,
            events,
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
    fixture
        .service
        .compile("p", CompileOptions::default())
        .unwrap();
    fixture.wait_for_states(2);
    assert_eq!(
        fixture.states(),
        [CompileState::Running, CompileState::Succeeded]
    );
    assert!(fixture.service.read_pdf("p").unwrap().starts_with(b"%PDF"));
}

#[test]
fn the_pdf_is_missing_until_a_build_leaves_one() {
    let fixture = Fixture::new(Some(&project("minimal")), None);
    let error = fixture.service.read_pdf("p").unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[test]
fn reading_the_pdf_leaves_it_free_to_be_replaced() {
    let fixture = Fixture::new(Some(&project("minimal")), None);
    let pdf = fixture._sandbox.path().join("builds/p/main.pdf");
    fs::create_dir_all(pdf.parent().unwrap()).unwrap();
    fs::write(&pdf, b"old").unwrap();
    assert_eq!(fixture.service.read_pdf("p").unwrap(), b"old");
    // On Windows this fails if the read left the file open.
    fs::remove_file(&pdf).unwrap();
    fs::write(&pdf, b"new").unwrap();
    assert_eq!(fixture.service.read_pdf("p").unwrap(), b"new");
}
