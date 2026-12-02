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

/// The configured path if it is a file, else `tectonic` on `PATH`, else `~/bin` and `~/.cargo/bin`.
pub fn discover(configured: Option<&str>) -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "tectonic.exe"
    } else {
        "tectonic"
    };
    if let Some(path) = configured.filter(|path| !path.is_empty()) {
        return PathBuf::from(path).is_file().then(|| PathBuf::from(path));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_default();
    std::env::split_paths(&path)
        .chain([home.join("bin"), home.join(".cargo").join("bin")])
        .map(|folder| folder.join(name))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_configured_path_that_is_not_a_file_is_not_replaced_by_a_search() {
        assert_eq!(discover(Some("/definitely/not/here/tectonic")), None);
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
