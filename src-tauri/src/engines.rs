//! TeX engines: how to start one and how to read what it prints.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::process::Command;

use tinteiro_core::diagnostics::{Diagnostic, parse_tectonic_line, parse_tex_line};
use tinteiro_core::paths::RelPath;

use crate::model::CompileEngine;

pub fn decode_tex(bytes: &[u8]) -> Cow<'_, str> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::{CP_ACP, MultiByteToWideChar};

        // TeX Live on Windows can write file names in the system ANSI code page.
        if std::str::from_utf8(bytes).is_err()
            && let Ok(length) = i32::try_from(bytes.len())
        {
            let mut wide = vec![0u16; bytes.len()];
            // Both pointers name buffers of the lengths passed to Windows, with no overlap.
            let count = unsafe {
                MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), length, wide.as_mut_ptr(), length)
            };
            if count > 0 {
                return Cow::Owned(String::from_utf16_lossy(&wide[..count as usize]));
            }
        }
    }
    String::from_utf8_lossy(bytes)
}

pub struct CompileJob {
    pub main: RelPath,
    pub root: PathBuf,
    pub out_dir: PathBuf,
    pub draft: bool,
    pub halt_on_error: bool,
}

pub trait Compiler: Send + Sync {
    fn command(&self, job: &CompileJob) -> Command;
    fn parse(&self, line: &str) -> Option<Diagnostic>;
    fn parse_at(&self, line: &str, _root: &Path) -> Option<Diagnostic> {
        self.parse(line)
    }
    fn buffers_diagnostics(&self) -> bool {
        false
    }
    fn starts_pass(&self, _line: &str) -> bool {
        false
    }
}

pub struct Tectonic {
    pub exe: PathBuf,
}

impl Compiler for Tectonic {
    fn command(&self, job: &CompileJob) -> Command {
        let mut command = Command::new(&self.exe);
        command
            .args(["-X", "compile", "--outdir"])
            .arg(&job.out_dir)
            .args([
                "--synctex",
                "--keep-logs",
                "--keep-intermediates",
                "--untrusted",
            ])
            .current_dir(&job.root);
        // Always a full run: Tectonic never reads the .aux, .toc or .bbl of an earlier
        // run, so a single pass loses the contents and every reference.
        if job.draft {
            command.args(["--outfmt", "xdv", "--pass", "tex"]);
        }
        if !job.halt_on_error {
            command.args(["-Z", "continue-on-errors"]);
        }
        command.args(["--", job.main.as_str()]);
        command
    }

    fn parse(&self, line: &str) -> Option<Diagnostic> {
        parse_tectonic_line(line)
    }
}

pub struct Latexmk {
    pub exe: PathBuf,
    pub engine: CompileEngine,
}

impl Compiler for Latexmk {
    fn command(&self, job: &CompileJob) -> Command {
        let mode = match self.engine {
            CompileEngine::XeLaTeX => "-pdfxe",
            CompileEngine::LuaLaTeX => "-pdflua",
            _ => "-pdf",
        };
        let mut output = std::ffi::OsString::from("-outdir=");
        output.push(&job.out_dir);
        let mut command = Command::new(&self.exe);
        command
            .args([
                "-norc",
                mode,
                "-no-shell-escape",
                "-interaction=nonstopmode",
                "-file-line-error",
                "-synctex=1",
            ])
            .arg(output)
            .current_dir(&job.root);
        if job.halt_on_error {
            command.arg("-halt-on-error");
        }
        if let Some(bin) = self.exe.parent() {
            let path = std::env::var_os("PATH").unwrap_or_default();
            if let Ok(path) = std::env::join_paths(
                std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(&path)),
            ) {
                command.env("PATH", path);
            }
        }
        command.arg(format!("./{}", job.main));
        command
    }

    fn parse(&self, line: &str) -> Option<Diagnostic> {
        parse_tex_line(line, Path::new(""))
    }

    fn parse_at(&self, line: &str, root: &Path) -> Option<Diagnostic> {
        parse_tex_line(line, root)
    }

    fn buffers_diagnostics(&self) -> bool {
        true
    }

    fn starts_pass(&self, line: &str) -> bool {
        let rule = match self.engine {
            CompileEngine::XeLaTeX => "xelatex",
            CompileEngine::LuaLaTeX => "lualatex",
            _ => "pdflatex",
        };
        line.strip_prefix("Run number ")
            .and_then(|line| line.trim_end().split_once(" of rule '"))
            .is_some_and(|(number, name)| {
                number.parse::<u32>().is_ok() && name.strip_suffix('\'') == Some(rule)
            })
    }
}

/// The configured binary, then the bundled sidecar, then an installed Tectonic.
pub fn discover(configured: Option<&str>) -> Option<PathBuf> {
    let binary = |name| format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let bundled = std::env::current_exe()
        .ok()
        .map(|path| path.with_file_name(binary("tinteiro-tectonic")));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_default();
    let installed = std::env::split_paths(&path)
        .chain([home.join("bin"), home.join(".cargo").join("bin")])
        .map(|folder| folder.join(binary("tectonic")));
    discover_from(configured, bundled, installed)
}

pub fn discover_latexmk(configured: Option<&str>) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let binary = format!("latexmk{}", std::env::consts::EXE_SUFFIX);
    let standard = cfg!(target_os = "macos").then(|| PathBuf::from("/Library/TeX/texbin"));
    discover_from(
        configured,
        None,
        std::env::split_paths(&path)
            .chain(standard)
            .filter(|dir| dir.is_absolute())
            .map(|folder| folder.join(&binary)),
    )
}

fn discover_from(
    configured: Option<&str>,
    bundled: Option<PathBuf>,
    installed: impl IntoIterator<Item = PathBuf>,
) -> Option<PathBuf> {
    if let Some(path) = configured.filter(|path| !path.is_empty()) {
        return PathBuf::from(path).is_file().then(|| PathBuf::from(path));
    }
    bundled
        .into_iter()
        .chain(installed)
        .find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_configured_path_that_is_not_a_file_is_not_replaced_by_a_search() {
        assert_eq!(discover(Some("/definitely/not/here/tectonic")), None);
    }

    #[test]
    fn prefers_a_configured_engine_then_the_bundled_sidecar() {
        let temp = tempfile::tempdir().unwrap();
        let bundled = temp.path().join("bundled");
        let installed = temp.path().join("installed");
        let configured = temp.path().join("configured");
        for path in [&bundled, &installed, &configured] {
            std::fs::write(path, "").unwrap();
        }
        let find = |path| discover_from(path, Some(bundled.clone()), [installed.clone()]);
        assert_eq!(find(configured.to_str()), Some(configured.clone()));
        assert_eq!(find(None), Some(bundled.clone()));
        std::fs::remove_file(&bundled).unwrap();
        assert_eq!(find(None), Some(installed.clone()));
    }

    #[test]
    fn the_command_runs_in_the_project_with_a_relative_main_file() {
        let job = CompileJob {
            main: RelPath::new("sub/main.tex").unwrap(),
            root: PathBuf::from("root"),
            out_dir: PathBuf::from("out"),
            draft: false,
            halt_on_error: true,
        };
        let command = Tectonic {
            exe: "tectonic".into(),
        }
        .command(&job);
        let args: Vec<_> = command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(&args[..2], ["-X", "compile"]);
        assert!(!args.iter().any(|arg| arg == "--reruns"), "{args:?}");
        assert_eq!(args.last().unwrap(), "sub/main.tex");
        assert_eq!(
            command.get_current_dir(),
            Some(std::path::Path::new("root"))
        );
    }
}
