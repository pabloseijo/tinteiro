//! Runs the core against the small projects in `tests/projects/`.

use std::fs;
use std::path::{Path, PathBuf};

use tinteiro_core::paths::RelPath;
use tinteiro_core::project::find_root_documents;
use tinteiro_core::scan::scan;

const PROJECTS: [&str; 6] = [
    "minimal",
    "multifile",
    "bibliography",
    "errors",
    "unicode path",
    "longlines",
];

fn project_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/projects")
        .join(name)
}

fn collect_tex(root: &Path, dir: &Path, out: &mut Vec<(RelPath, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_tex(root, &path, out);
        } else if path.extension().is_some_and(|extension| extension == "tex") {
            let relative = path.strip_prefix(root).unwrap();
            let text: Vec<&str> = relative
                .components()
                .map(|c| c.as_os_str().to_str().unwrap())
                .collect();
            out.push((
                RelPath::new(&text.join("/")).unwrap(),
                fs::read_to_string(&path).unwrap(),
            ));
        }
    }
}

fn tex_files(name: &str) -> Vec<(RelPath, String)> {
    let root = project_dir(name);
    let mut files = Vec::new();
    collect_tex(&root, &root, &mut files);
    files
}

fn roots(name: &str) -> Vec<String> {
    let files = tex_files(name);
    let borrowed: Vec<(RelPath, &str)> = files
        .iter()
        .map(|(path, text)| (path.clone(), text.as_str()))
        .collect();
    find_root_documents(&borrowed)
        .iter()
        .map(|path| path.as_str().to_owned())
        .collect()
}

#[test]
fn finds_the_root_document_of_each_project() {
    assert_eq!(roots("minimal"), ["main.tex"]);
    assert_eq!(roots("multifile"), ["main.tex"]);
    assert_eq!(roots("bibliography"), ["main.tex"]);
    assert_eq!(roots("longlines"), ["main.tex"]);
}

#[test]
fn a_project_can_have_several_roots() {
    assert_eq!(roots("errors"), ["main.tex", "missing-file.tex"]);
}

#[test]
fn works_with_spaces_and_non_ascii_in_paths() {
    assert_eq!(roots("unicode path"), ["Ñandú/main.tex"]);
}

#[test]
fn included_files_and_verbatim_examples_are_not_roots() {
    let files = tex_files("multifile");
    let names: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    assert!(names.contains(&"sections/intro.tex"));
    assert!(names.contains(&"sections/methods.tex"));
    assert_eq!(roots("multifile"), ["main.tex"]);
}

#[test]
fn tokens_cover_every_byte_of_every_fixture() {
    for name in PROJECTS {
        for (path, text) in tex_files(name) {
            let mut expected_start = 0;
            for token in scan(&text) {
                assert_eq!(token.start, expected_start, "{name}/{path}");
                expected_start = token.end;
            }
            assert_eq!(expected_start, text.len(), "{name}/{path}");
        }
    }
}

#[test]
fn the_long_lines_fixture_has_the_size_the_performance_budget_assumes() {
    let (_, text) = tex_files("longlines")
        .into_iter()
        .find(|(p, _)| p.as_str() == "long.tex")
        .unwrap();
    let longest = text.lines().map(str::len).max().unwrap();
    assert!(text.len() >= 25_000, "{} bytes", text.len());
    assert!(longest >= 1_500, "longest line {longest}");
}
