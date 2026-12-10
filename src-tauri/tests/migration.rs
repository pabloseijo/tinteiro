//! Projects moved between editors: a ZIP round trip must keep every byte and the imported copy
//! must compile with complete references. Compiling needs Tectonic, so that test is `#[ignore]`d
//! (`cargo test --test migration -- --ignored`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use tinteiro_app::engines::{CompileJob, Compiler, Tectonic, discover};
use tinteiro_app::services::archive::{export_zip, import_zip};
use tinteiro_core::paths::RelPath;

const PROJECTS: [(&str, &str); 3] = [
    ("article", "main.tex"),
    ("thesis", "main.tex"),
    ("presentation", "slides.tex"),
];

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/migration")
        .join(name)
}

fn files(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(root, &path, out);
        } else {
            let rel = path.strip_prefix(root).unwrap().to_path_buf();
            out.insert(rel, fs::read(path).unwrap());
        }
    }
}

fn round_trip(name: &str, sandbox: &Path) -> PathBuf {
    let archive = sandbox.join(format!("{name}.zip"));
    export_zip(&fixture(name), &archive).unwrap();
    let imported = sandbox.join(format!("{name} importado ñ"));
    import_zip(&archive, &imported).unwrap();
    imported
}

/// The Tectonic fetched for bundling, or the one installed on this computer.
fn tectonic() -> PathBuf {
    fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("binaries"))
        .into_iter()
        .flatten()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.contains(std::env::consts::ARCH)
                && name.contains(if cfg!(target_os = "macos") {
                    "apple"
                } else {
                    std::env::consts::OS
                })
        })
        .or_else(|| discover(None))
        .expect("Tectonic: run `node scripts/fetch-tectonic.mjs`")
}

#[test]
fn a_zip_round_trip_keeps_every_byte() {
    let sandbox = TempDir::new().unwrap();
    for (name, _) in PROJECTS {
        let imported = round_trip(name, sandbox.path());
        let (mut before, mut after) = (BTreeMap::new(), BTreeMap::new());
        files(&fixture(name), &fixture(name), &mut before);
        files(&imported, &imported, &mut after);
        assert!(before.len() > 1, "{name} has no companion files");
        assert_eq!(before, after, "{name}");
    }
}

#[test]
#[ignore = "needs tectonic and, the first time, a network"]
fn imported_projects_compile_with_every_reference() {
    let sandbox = TempDir::new().unwrap();
    let exe = tectonic();
    for (name, main) in PROJECTS {
        let root = round_trip(name, sandbox.path());
        let out_dir = sandbox.path().join(format!("{name}-out"));
        fs::create_dir_all(&out_dir).unwrap();
        let output = Tectonic { exe: exe.clone() }
            .command(&CompileJob {
                main: RelPath::new(main).unwrap(),
                root,
                out_dir: out_dir.clone(),
                draft: false,
                halt_on_error: true,
            })
            .output()
            .unwrap();
        let console = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{name}: {console}");

        let stem = main.trim_end_matches(".tex");
        assert!(out_dir.join(format!("{stem}.pdf")).is_file(), "{name}");
        let log = fs::read_to_string(out_dir.join(format!("{stem}.log")));
        let log = log.unwrap_or_else(|error| panic!("{name} has no log: {error}"));
        assert!(!log.contains("undefined"), "{name}: {log}");
    }
}
