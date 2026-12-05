//! One compilation per project at a time. A request that arrives while one runs is remembered
//! and starts once more when the current run ends, so requests never pile up.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use command_group::{CommandGroup, GroupChild};
use tempfile::TempDir;
use tinteiro_core::diagnostics::{
    Diagnostic, Severity, environment_origin, has_unclosed_environment,
};
use tinteiro_core::paths::RelPath;
use tinteiro_core::preamble::analyse_structure;
use tinteiro_core::project::{FileKind, classify};
use tinteiro_core::synctex::{PdfRect, SourcePos, SyncTex};

use crate::engines::{
    CompileJob, Compiler, Latexmk, Tectonic, decode_tex, discover, discover_latexmk,
};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::{
    CompileDiagnostics, CompileEngine, CompileEvent, CompileLog, CompileOptions, CompileState,
    CompileStateChanged,
};
use crate::session::{Session, Sessions, lock};
use crate::tree;

pub type CompileSink = Arc<dyn Fn(CompileEvent) + Send + Sync>;

const BATCH: Duration = Duration::from_millis(50);

struct Slot {
    id: u32,
    child: Arc<Mutex<GroupChild>>,
    cancelled: Arc<AtomicBool>,
    pending: Option<CompileOptions>,
}

/// What `watch` needs to follow one running compilation.
struct Run {
    session: Arc<Session>,
    project: String,
    id: u32,
    compiler: Arc<dyn Compiler>,
    lines: Receiver<String>,
    child: Arc<Mutex<GroupChild>>,
    cancelled: Arc<AtomicBool>,
    output: Arc<Output>,
    workspace: Option<Arc<TempDir>>,
    draft: bool,
    fast_pass: bool,
    options: CompileOptions,
}

struct Workspace {
    engine: CompileEngine,
    engine_path: Option<String>,
    halt_on_error: bool,
    main: RelPath,
    structural_hash: String,
    warm: bool,
    directory: Arc<TempDir>,
}

struct Output {
    id: u32,
    pdf: PathBuf,
    synctex: OnceLock<Option<SyncTex>>,
    _dir: TempDir,
}

impl Output {
    fn sync_map(&self, session: &Session) -> Option<&SyncTex> {
        self.synctex
            .get_or_init(|| {
                let gzip = std::fs::File::open(self.pdf.with_extension("synctex.gz"));
                let (file, compressed) = match gzip {
                    Ok(file) => (file, true),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => (
                        std::fs::File::open(self.pdf.with_extension("synctex")).ok()?,
                        false,
                    ),
                    Err(_) => return None,
                };
                SyncTex::read_with_decoder(
                    file,
                    compressed,
                    |name| sync_source(session, name),
                    decode_tex,
                )
                .ok()
            })
            .as_ref()
    }
}

pub struct CompileService {
    sessions: Arc<Sessions>,
    builds: PathBuf,
    sink: CompileSink,
    /// Replaces the engine search; tests use it to run a stand-in.
    fixed: Option<Arc<dyn Compiler>>,
    next_id: AtomicU32,
    slots: Mutex<HashMap<String, Slot>>,
    published: Mutex<HashMap<String, Arc<Output>>>,
    workspaces: Mutex<HashMap<String, Workspace>>,
}

impl CompileService {
    pub fn new(
        sessions: Arc<Sessions>,
        builds: PathBuf,
        sink: CompileSink,
        fixed: Option<Arc<dyn Compiler>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            sessions,
            builds,
            sink,
            fixed,
            next_id: AtomicU32::new(1),
            slots: Mutex::new(HashMap::new()),
            published: Mutex::new(HashMap::new()),
            workspaces: Mutex::new(HashMap::new()),
        })
    }

    /// Starts a compilation, or marks the running one to repeat. Returns the running id.
    pub fn compile(self: &Arc<Self>, project: &str, options: CompileOptions) -> AppResult<u32> {
        let session = self.sessions.get(project)?;
        let mut slots = lock(&self.slots);
        if let Some(slot) = slots.get_mut(project) {
            let mut options = options;
            options.scratch |= slot.pending.as_ref().is_some_and(|pending| pending.scratch);
            slot.pending = Some(options);
            return Ok(slot.id);
        }
        self.start(session, options, &mut slots)
    }

    fn start(
        self: &Arc<Self>,
        session: Arc<Session>,
        options: CompileOptions,
        slots: &mut HashMap<String, Slot>,
    ) -> AppResult<u32> {
        let project = &session.id;
        let main = session
            .main_file()
            .ok_or_else(|| AppError::new(ErrorCode::NoMainFile, "the project has no main file"))?;
        if self.fixed.is_none() && options.engine == CompileEngine::FastTex {
            return self.start_fasttex(session, main, options);
        }
        let compiler: Arc<dyn Compiler> = match &self.fixed {
            Some(compiler) => compiler.clone(),
            None if options.engine == CompileEngine::Tectonic => {
                let exe = discover(options.engine_path.as_deref()).ok_or_else(|| {
                    AppError::new(ErrorCode::EngineMissing, "no tectonic executable was found")
                })?;
                Arc::new(Tectonic { exe })
            }
            None => {
                let exe = discover_latexmk(options.engine_path.as_deref()).ok_or_else(|| {
                    let mut error =
                        AppError::new(ErrorCode::EngineMissing, "no latexmk executable was found");
                    error.message_key = "compile.latexmkMissing".into();
                    error
                })?;
                Arc::new(Latexmk {
                    exe,
                    engine: options.engine,
                })
            }
        };
        let project_builds = self.builds.join(project);
        std::fs::create_dir_all(&project_builds)?;
        let dir = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(&project_builds)?;
        let main_source =
            std::fs::read_to_string(tree::path_of(&session.root, &main)).unwrap_or_default();
        let structural_hash = analyse_structure(&main_source, &[]).structural_hash;

        let mut workspaces = lock(&self.workspaces);
        if options.scratch {
            workspaces.remove(project);
        }
        let (workspace, fast_pass) = if !options.draft {
            let can_reuse = workspaces.get(project).is_some_and(|workspace| {
                workspace.engine == options.engine
                    && workspace.main == main
                    && workspace.engine_path == options.engine_path
                    && workspace.halt_on_error == options.halt_on_error
            });
            if !can_reuse {
                let directory = tempfile::Builder::new()
                    .prefix("work-")
                    .tempdir_in(&project_builds)?;
                workspaces.insert(
                    project.clone(),
                    Workspace {
                        engine: options.engine,
                        engine_path: options.engine_path.clone(),
                        halt_on_error: options.halt_on_error,
                        main: main.clone(),
                        structural_hash: structural_hash.clone(),
                        warm: false,
                        directory: Arc::new(directory),
                    },
                );
            }
            let entry = workspaces.get_mut(project).unwrap();
            let fast = options.engine == CompileEngine::Tectonic
                && entry.warm
                && entry.structural_hash == structural_hash;
            entry.structural_hash = structural_hash;
            (Some(entry.directory.clone()), fast)
        } else {
            (None, false)
        };
        drop(workspaces);
        let out_dir = workspace
            .as_ref()
            .map_or_else(|| dir.path(), |work| work.path())
            .to_path_buf();
        let pdf = pdf_path(dir.path(), &main);
        let mut command = compiler.command(&CompileJob {
            main,
            root: session.root.clone(),
            out_dir,
            draft: options.draft,
            halt_on_error: options.halt_on_error,
            fast_pass,
        });
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.group_spawn()?;
        let (tx, lines) = mpsc::sync_channel(1024);
        let output = child.inner();
        if let Some(stdout) = output.stdout.take() {
            read_lines(stdout, tx.clone());
        }
        if let Some(stderr) = output.stderr.take() {
            read_lines(stderr, tx);
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let child = Arc::new(Mutex::new(child));
        let cancelled = Arc::new(AtomicBool::new(false));
        slots.insert(
            project.to_owned(),
            Slot {
                id,
                child: child.clone(),
                cancelled: cancelled.clone(),
                pending: None,
            },
        );
        let run = Run {
            project: project.clone(),
            session,
            id,
            compiler,
            lines,
            child,
            cancelled,
            workspace,
            draft: options.draft,
            fast_pass,
            options,
            output: Arc::new(Output {
                id,
                pdf,
                synctex: OnceLock::new(),
                _dir: dir,
            }),
        };
        let service = self.clone();
        std::thread::spawn(move || {
            let state = service.watch(&run);
            let mut slots = lock(&service.slots);
            let project = run.project.clone();
            let retry_full = run.fast_pass && state == CompileState::Failed;
            let retry_options = run.options.clone();
            if run.workspace.is_some() {
                if state == CompileState::Succeeded {
                    if let Some(ws) = lock(&service.workspaces).get_mut(&project) {
                        ws.warm = true;
                    }
                } else {
                    lock(&service.workspaces).remove(&project);
                }
            }
            drop(run);
            let pending = slots.remove(&project).and_then(|slot| slot.pending);
            let next = pending.or_else(|| retry_full.then_some(retry_options));
            if let Some(options) = next
                && let Some(session) = service.sessions.find(&project)
                && let Err(error) = service.start(session, options, &mut slots)
            {
                service.report_start_failure(&project, error);
            }
        });
        Ok(id)
    }

    fn start_fasttex(
        self: &Arc<Self>,
        session: Arc<Session>,
        main: RelPath,
        options: CompileOptions,
    ) -> AppResult<u32> {
        let project = session.id.clone();
        let project_builds = self.builds.join(&project);
        std::fs::create_dir_all(&project_builds)?;
        let dir = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(&project_builds)?;
        let pdf = pdf_path(dir.path(), &main);
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let service = self.clone();
        std::thread::spawn(move || {
            let started = Instant::now();
            (service.sink)(CompileEvent::State(CompileStateChanged {
                project: project.clone(),
                compile: id,
                state: CompileState::Running,
                elapsed_ms: 0,
            }));
            let main_path = tree::path_of(&session.root, &main);
            let Ok(source) = std::fs::read_to_string(&main_path) else {
                (service.sink)(CompileEvent::State(CompileStateChanged {
                    project,
                    compile: id,
                    state: CompileState::Failed,
                    elapsed_ms: started.elapsed().as_millis() as u64,
                }));
                return;
            };
            let compiled = tinteiro_fasttex::compile_to_pdf(&source, Some(&session.root));
            let warnings: Vec<Diagnostic> = compiled
                .warnings
                .into_iter()
                .map(|message| Diagnostic {
                    severity: Severity::Warning,
                    file: Some(main.clone()),
                    line: None,
                    message,
                    excerpt: None,
                })
                .collect();
            if !warnings.is_empty() {
                (service.sink)(CompileEvent::Diagnostics(CompileDiagnostics {
                    project: project.clone(),
                    compile: id,
                    items: warnings,
                }));
            }
            let elapsed_ms = started.elapsed().as_millis() as u64;
            let state = if options.draft {
                CompileState::Checked
            } else if std::fs::write(&pdf, &compiled.pdf).is_ok() {
                lock(&service.published).insert(
                    project.clone(),
                    Arc::new(Output {
                        id,
                        pdf,
                        synctex: OnceLock::new(),
                        _dir: dir,
                    }),
                );
                CompileState::Succeeded
            } else {
                CompileState::Failed
            };
            (service.sink)(CompileEvent::Log(CompileLog {
                project: project.clone(),
                compile: id,
                chunk: format!(
                    "FastTeX (Rust): compiled {} page(s) in {:.2} ms\n",
                    compiled.pages,
                    compiled.elapsed_us as f64 / 1000.0
                ),
            }));
            (service.sink)(CompileEvent::State(CompileStateChanged {
                project,
                compile: id,
                state,
                elapsed_ms,
            }));
        });
        Ok(id)
    }

    /// Reads the published output for this compilation. A newer run writes to a separate directory.
    pub fn read_pdf(&self, project: &str, compile: u32) -> AppResult<Vec<u8>> {
        self.sessions.get(project)?;
        let output = self.output(project, compile).ok_or_else(|| {
            AppError::new(ErrorCode::NotFound, "no PDF published for this compilation")
        })?;
        Ok(std::fs::read(&output.pdf)?)
    }

    fn output(&self, project: &str, compile: u32) -> Option<Arc<Output>> {
        lock(&self.published)
            .get(project)
            .filter(|output| output.id == compile)
            .cloned()
    }

    pub fn synctex_forward(
        &self,
        project: &str,
        compile: u32,
        file: &RelPath,
        line: u32,
    ) -> Vec<PdfRect> {
        let Ok(session) = self.sessions.get(project) else {
            return Vec::new();
        };
        let Some(output) = self.output(project, compile) else {
            return Vec::new();
        };
        let Some(file) = sync_source(&session, file.as_str()) else {
            return Vec::new();
        };
        output
            .sync_map(&session)
            .map_or_else(Vec::new, |map| map.forward(&file, line))
    }

    pub fn synctex_inverse(
        &self,
        project: &str,
        compile: u32,
        page: u32,
        x: f64,
        y: f64,
    ) -> Option<SourcePos> {
        let session = self.sessions.get(project).ok()?;
        let output = self.output(project, compile)?;
        let source = output.sync_map(&session)?.inverse(page, x, y)?;
        session
            .resolve_existing(&source.file)
            .ok()?
            .is_file()
            .then_some(source)
    }

    /// Stops compilation and releases its published output.
    pub fn close(&self, project: &str) {
        self.cancel(project);
        lock(&self.workspaces).remove(project);
        lock(&self.published).remove(project);
    }

    /// Kills the engine and everything it started. A repeat that was waiting is not started.
    pub fn cancel(&self, project: &str) {
        if let Some(slot) = lock(&self.slots).get_mut(project) {
            slot.pending = None;
            slot.cancelled.store(true, Ordering::SeqCst);
            // A process that already exited was reaped; killing its group could hit a reused id.
            let mut child = lock(&slot.child);
            if matches!(child.try_wait(), Ok(None)) {
                let _ = child.kill();
            }
        }
    }

    fn watch(&self, run: &Run) -> CompileState {
        let started = Instant::now();
        let current = || {
            self.sessions
                .find(&run.project)
                .is_some_and(|session| Arc::ptr_eq(&session, &run.session))
        };
        let announce = |state| {
            if !current() {
                return;
            }
            (self.sink)(CompileEvent::State(CompileStateChanged {
                project: run.project.clone(),
                compile: run.id,
                state,
                elapsed_ms: started.elapsed().as_millis() as u64,
            }));
        };
        announce(CompileState::Running);
        let (mut log, mut items) = (String::new(), Vec::new());
        let mut errors = false;
        let mut flushed = Instant::now();
        let flush = |log: &mut String, items: &mut Vec<_>, last: bool| {
            if !current() {
                log.clear();
                items.clear();
                return;
            }
            if !log.is_empty() {
                (self.sink)(CompileEvent::Log(CompileLog {
                    project: run.project.clone(),
                    compile: run.id,
                    chunk: std::mem::take(log),
                }));
            }
            if !items.is_empty() && (last || !run.compiler.buffers_diagnostics()) {
                (self.sink)(CompileEvent::Diagnostics(CompileDiagnostics {
                    project: run.project.clone(),
                    compile: run.id,
                    items: std::mem::take(items),
                }));
            }
        };
        loop {
            match run.lines.recv_timeout(BATCH) {
                Ok(line) => {
                    // latexmk can recover from a failed pass, for example by creating an
                    // output subfolder for a nested \include. Report the final pass only.
                    if run.compiler.starts_pass(&line) {
                        items.clear();
                        errors = false;
                    }
                    if let Some(mut item) = run.compiler.parse_at(&line, &run.session.root) {
                        errors |= item.severity == Severity::Error;
                        attach_source(&run.session, &mut item);
                        items.push(item);
                    }
                    log.push_str(&line);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if flushed.elapsed() >= BATCH {
                flush(&mut log, &mut items, false);
                flushed = Instant::now();
            }
        }
        flush(&mut log, &mut items, true);
        // Polling, not `wait`: `cancel` needs the lock to kill a process that closed its pipes.
        let exited_ok = loop {
            match lock(&run.child).try_wait() {
                Ok(Some(status)) => break status.success(),
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                Err(_) => break false,
            }
        };
        let completed = exited_ok && !errors;
        let output_ready =
            completed && !run.draft && !run.cancelled.load(Ordering::SeqCst) && publish_pdf(run);
        let end = {
            // Serialize publication with cancellation. Readers take their own reference so a
            // replacement can retire this directory even while its PDF is being read.
            let _slots = lock(&self.slots);
            if run.cancelled.load(Ordering::SeqCst) || !current() {
                CompileState::Cancelled
            } else if completed && run.draft {
                CompileState::Checked
            } else if output_ready {
                lock(&self.published).insert(run.project.clone(), run.output.clone());
                CompileState::Succeeded
            } else {
                CompileState::Failed
            }
        };
        announce(end);
        end
    }

    fn report_start_failure(&self, project: &str, error: AppError) {
        let compile = self.next_id.fetch_add(1, Ordering::Relaxed);
        let event = |state| {
            CompileEvent::State(CompileStateChanged {
                project: project.into(),
                compile,
                state,
                elapsed_ms: 0,
            })
        };
        (self.sink)(event(CompileState::Running));
        (self.sink)(CompileEvent::Diagnostics(CompileDiagnostics {
            project: project.into(),
            compile,
            items: vec![Diagnostic {
                severity: Severity::Error,
                file: None,
                line: None,
                message: error.detail,
                excerpt: None,
            }],
        }));
        (self.sink)(event(CompileState::Failed));
    }
}

fn publish_pdf(run: &Run) -> bool {
    let Some(workspace) = &run.workspace else {
        return run.output.pdf.is_file();
    };
    let from = workspace.path().join(run.output.pdf.file_name().unwrap());
    if std::fs::copy(&from, &run.output.pdf).is_err() {
        return false;
    }
    for extension in ["synctex.gz", "synctex"] {
        let map = from.with_extension(extension);
        if map.is_file() {
            let _ = std::fs::copy(map, run.output.pdf.with_extension(extension));
        }
    }
    true
}

fn sync_source(session: &Session, name: &str) -> Option<RelPath> {
    if name.is_empty() {
        return None;
    }
    let path = dunce::canonicalize(session.root.join(name)).ok()?;
    let file = RelPath::new(path.strip_prefix(&session.root).ok()?.to_str()?).ok()?;
    (classify(&file) == FileKind::Tex
        && !tinteiro_core::project::is_ignored(&file)
        && path.is_file())
    .then_some(file)
}

fn read_source(session: &Session, rel: &RelPath) -> Option<String> {
    let path = session.resolve_existing(rel).ok()?;
    std::fs::read_to_string(path).ok()
}

fn attach_source(session: &Session, item: &mut Diagnostic) {
    if let Some((environment, line)) = environment_origin(&item.message) {
        // LaTeX reports the closer's file. The opener can be in an included source file.
        let reported = item.file.as_ref().and_then(|file| {
            let source = read_source(session, file)?;
            has_unclosed_environment(&source, environment, line).then(|| file.clone())
        });
        let origin = reported.or_else(|| {
            let tree = tree::list(&session.root).ok()?;
            let mut candidates = tree::files(&tree).into_iter().filter(|file| {
                classify(file) == FileKind::Tex
                    && read_source(session, file)
                        .is_some_and(|text| has_unclosed_environment(&text, environment, line))
            });
            let one = candidates.next()?;
            // If several source files fit, retain the compiler's location.
            candidates.next().is_none().then_some(one)
        });
        if let Some(file) = origin {
            item.file = Some(file);
            item.line = Some(line);
        }
    }

    if let (Some(file), Some(line)) = (&item.file, item.line) {
        item.excerpt = line.checked_sub(1).and_then(|index| {
            let source = read_source(session, file)?;
            source.lines().nth(index as usize).map(str::to_owned)
        });
    }
}

fn pdf_path(out_dir: &std::path::Path, main: &RelPath) -> PathBuf {
    out_dir.join(std::path::Path::new(main.file_name()).with_extension("pdf"))
}

const MAX_LOG_LINE_BYTES: usize = 64 * 1024;

fn read_lines(source: impl Read + Send + 'static, lines: SyncSender<String>) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(source);
        let mut bytes = Vec::new();
        loop {
            bytes.clear();
            let mut limited = (&mut reader).take(MAX_LOG_LINE_BYTES as u64);
            match limited.read_until(b'\n', &mut bytes) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if lines.send(decode_tex(&bytes).into_owned()).is_err() {
                        break;
                    }
                }
            }
        }
    });
}
