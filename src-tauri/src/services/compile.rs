//! One compilation per project at a time. A request that arrives while one runs is remembered
//! and starts once more when the current run ends, so requests never pile up.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use command_group::{CommandGroup, GroupChild};
use tinteiro_core::paths::RelPath;

use crate::engines::{CompileJob, Compiler, Tectonic, discover};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::{
    CompileDiagnostics, CompileEvent, CompileLog, CompileOptions, CompileState, CompileStateChanged,
};
use crate::session::{Sessions, lock};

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
    project: String,
    id: u32,
    compiler: Arc<dyn Compiler>,
    lines: Receiver<String>,
    child: Arc<Mutex<GroupChild>>,
    cancelled: Arc<AtomicBool>,
    pdf: PathBuf,
}

pub struct CompileService {
    sessions: Arc<Sessions>,
    builds: PathBuf,
    sink: CompileSink,
    /// Replaces the engine search; tests use it to run a stand-in.
    fixed: Option<Arc<dyn Compiler>>,
    next_id: AtomicU32,
    slots: Mutex<HashMap<String, Slot>>,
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
        let out_dir = self.builds.join(project);
        std::fs::create_dir_all(&out_dir)?;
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
            project: project.to_owned(),
            id,
            compiler,
            lines,
            child,
            cancelled,
            pdf,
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

    /// The bytes of the last PDF built for the project. The file is read and closed at once, so
    /// the next compilation can replace it on Windows.
    pub fn read_pdf(&self, project: &str) -> AppResult<Vec<u8>> {
        let main =
            self.sessions.get(project)?.main_file().ok_or_else(|| {
                AppError::new(ErrorCode::NoMainFile, "the project has no main file")
            })?;
        Ok(std::fs::read(pdf_path(&self.builds.join(project), &main))?)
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
                    items.extend(run.compiler.parse(&line));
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
        let end = if run.cancelled.load(Ordering::SeqCst) {
            CompileState::Cancelled
        } else if exited_ok && run.pdf.is_file() {
            CompileState::Succeeded
        } else {
            CompileState::Failed
        };
        announce(end);
        end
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
