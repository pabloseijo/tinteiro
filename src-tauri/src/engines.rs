//! TeX engines: how to start one and how to read what it prints.

use std::path::PathBuf;
use std::process::Command;

use tinteiro_core::diagnostics::{Diagnostic, parse_tectonic_line};
use tinteiro_core::paths::RelPath;

pub struct CompileJob {
    pub main: RelPath,
    pub root: PathBuf,
    pub out_dir: PathBuf,
}

pub trait Compiler: Send + Sync {
    fn command(&self, job: &CompileJob) -> Command;
    fn parse(&self, line: &str) -> Option<Diagnostic>;
}

pub struct Tectonic {
    pub exe: PathBuf,
}

impl Compiler for Tectonic {
    fn command(&self, job: &CompileJob) -> Command {
        let mut command = Command::new(&self.exe);
        command
            .args(["-X", "compile", job.main.as_str(), "--outdir"])
            .arg(&job.out_dir)
            .args(["--synctex", "--keep-logs", "--keep-intermediates"])
            .current_dir(&job.root);
        command
    }

    fn parse(&self, line: &str) -> Option<Diagnostic> {
        parse_tectonic_line(line)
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
        };
        let command = Tectonic {
            exe: "tectonic".into(),
        }
        .command(&job);
        let args: Vec<_> = command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(&args[..3], ["-X", "compile", "sub/main.tex"]);
        assert_eq!(
            command.get_current_dir(),
            Some(std::path::Path::new("root"))
        );
    }
}
