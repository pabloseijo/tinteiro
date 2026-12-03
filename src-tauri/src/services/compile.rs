//! One compilation per project at a time. A request that arrives while one runs is remembered
//! and starts once more when the current run ends, so requests never pile up.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use command_group::{CommandGroup, GroupChild};
use tempfile::TempDir;
use tinteiro_core::diagnostics::{Diagnostic, environment_origin, has_unclosed_environment};
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::{FileKind, classify};
use tinteiro_core::synctex::{PdfRect, SourcePos, SyncTex};

use crate::engines::{CompileJob, Compiler, Tectonic, discover};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::{
    CompileDiagnostics, CompileEvent, CompileLog, CompileOptions, CompileState, CompileStateChanged,
};
use crate::session::{Session, Sessions, lock};
use crate::tree;

pub type CompileSink = Arc<dyn Fn(CompileEvent) + Send + Sync>;

const BATCH: Duration = Duration::from_millis(50);

struct Slot {
    id: u32,
    child: Arc<Mutex<GroupChild>>,
    cancelled: Arc<AtomicBool>,
    rerun: bool,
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
                SyncTex::read(file, compressed, |name| sync_source(session, name)).ok()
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
        })
    }

    /// Starts a compilation, or marks the running one to repeat. Returns the running id.
    pub fn compile(self: &Arc<Self>, project: &str, options: CompileOptions) -> AppResult<u32> {
        let session = self.sessions.get(project)?;
        let main = session
            .main_file()
            .ok_or_else(|| AppError::new(ErrorCode::NoMainFile, "the project has no main file"))?;
        let mut slots = lock(&self.slots);
        if let Some(slot) = slots.get_mut(project) {
            slot.rerun = true;
            return Ok(slot.id);
        }
        let compiler: Arc<dyn Compiler> = match &self.fixed {
            Some(compiler) => compiler.clone(),
            None => {
                let exe = discover(options.engine_path.as_deref()).ok_or_else(|| {
                    AppError::new(ErrorCode::EngineMissing, "no tectonic executable was found")
                })?;
                Arc::new(Tectonic { exe })
            }
        };
        let project_builds = self.builds.join(project);
        std::fs::create_dir_all(&project_builds)?;
        let dir = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(&project_builds)?;
        let out_dir = dir.path().to_path_buf();
        let pdf = pdf_path(&out_dir, &main);
        let mut command = compiler.command(&CompileJob {
            main,
            root: session.root.clone(),
            out_dir,
        });
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.group_spawn()?;
        let (tx, lines) = mpsc::channel();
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
                rerun: false,
            },
        );
        drop(slots);

        let run = Run {
            session,
            project: project.to_owned(),
            id,
            compiler,
            lines,
            child,
            cancelled,
            output: Arc::new(Output {
                id,
                pdf,
                synctex: OnceLock::new(),
                _dir: dir,
            }),
        };
        let service = self.clone();
        std::thread::spawn(move || {
            service.watch(&run);
            let rerun = lock(&service.slots)
                .remove(&run.project)
                .is_some_and(|slot| slot.rerun && !slot.cancelled.load(Ordering::SeqCst));
            if rerun {
                let _ = service.compile(&run.project, options);
            }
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
        lock(&self.published).remove(project);
    }

    /// Kills the engine and everything it started. A repeat that was waiting is not started.
    pub fn cancel(&self, project: &str) {
        if let Some(slot) = lock(&self.slots).get_mut(project) {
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
        let announce = |state| {
            (self.sink)(CompileEvent::State(CompileStateChanged {
                project: run.project.clone(),
                compile: run.id,
                state,
                elapsed_ms: started.elapsed().as_millis() as u64,
            }));
        };
        announce(CompileState::Running);
        let (mut log, mut items) = (String::new(), Vec::new());
        let mut flushed = Instant::now();
        let flush = |log: &mut String, items: &mut Vec<_>| {
            if !log.is_empty() {
                (self.sink)(CompileEvent::Log(CompileLog {
                    project: run.project.clone(),
                    compile: run.id,
                    chunk: std::mem::take(log),
                }));
            }
            if !items.is_empty() {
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
                    if let Some(mut item) = run.compiler.parse(&line) {
                        attach_source(&run.session, &mut item);
                        items.push(item);
                    }
                    log.push_str(&line);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if flushed.elapsed() >= BATCH {
                flush(&mut log, &mut items);
                flushed = Instant::now();
            }
        }
        flush(&mut log, &mut items);
        // Polling, not `wait`: `cancel` needs the lock to kill a process that closed its pipes.
        let exited_ok = loop {
            match lock(&run.child).try_wait() {
                Ok(Some(status)) => break status.success(),
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                Err(_) => break false,
            }
        };
        let end = {
            // Serialize publication with cancellation. Readers take their own reference so a
            // replacement can retire this directory even while its PDF is being read.
            let _slots = lock(&self.slots);
            if run.cancelled.load(Ordering::SeqCst) {
                CompileState::Cancelled
            } else if exited_ok && run.output.pdf.is_file() {
                lock(&self.published).insert(run.project.clone(), run.output.clone());
                CompileState::Succeeded
            } else {
                CompileState::Failed
            }
        };
        announce(end);
        end
    }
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
    out_dir.join(format!("{}.pdf", main.file_name().trim_end_matches(".tex")))
}

fn read_lines(source: impl Read + Send + 'static, lines: Sender<String>) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(source);
        let mut bytes = Vec::new();
        // Engines may print Latin-1, so decode lossily instead of failing on a line.
        while reader
            .read_until(b'\n', &mut bytes)
            .is_ok_and(|read| read > 0)
        {
            if lines
                .send(String::from_utf8_lossy(&bytes).into_owned())
                .is_err()
            {
                break;
            }
            bytes.clear();
        }
    });
}
