use std::fs;
use std::sync::Arc;

use tempfile::tempdir;
use tinteiro_app::state::{AppDirs, AppState};

fn make_state(base: &std::path::Path) -> AppState {
    let dirs = AppDirs {
        config: base.join("config"),
        data: base.join("data"),
        cache: base.join("cache"),
        dictionaries: base.join("dictionaries"),
    };
    AppState::new(&dirs, Arc::new(|_| {}), Arc::new(|_| {}))
}

#[test]
fn scans_only_latex_projects_including_unicode_and_skips_hidden_or_non_latex() {
    let tmp = tempdir().unwrap();
    let state = make_state(tmp.path());
    let workspace = tmp.path().join("workspace");

    // 1. Regular LaTeX project
    let proj_a = workspace.join("paper-one");
    fs::create_dir_all(&proj_a).unwrap();
    fs::write(
        proj_a.join("main.tex"),
        "\\documentclass{article}\n\\begin{document}Hello\\end{document}\n",
    )
    .unwrap();

    // 2. Unicode path LaTeX project
    let proj_b = workspace.join("nested").join("Investigación");
    fs::create_dir_all(&proj_b).unwrap();
    fs::write(
        proj_b.join("memoria.tex"),
        "\\documentclass{report}\n\\begin{document}Ola\\end{document}\n",
    )
    .unwrap();

    // 3. Non-LaTeX folder (even with a commented \documentclass)
    let non_latex = workspace.join("notes");
    fs::create_dir_all(&non_latex).unwrap();
    fs::write(non_latex.join("readme.txt"), "just notes").unwrap();
    fs::write(
        non_latex.join("fragment.tex"),
        "% \\documentclass{article}\nHello",
    )
    .unwrap();

    // 4. Hidden folder containing a .tex file
    let hidden = workspace.join(".hidden-project");
    fs::create_dir_all(&hidden).unwrap();
    fs::write(hidden.join("main.tex"), "\\documentclass{article}\n").unwrap();

    // 5. Skipped dependency folder
    let deps = workspace.join("node_modules").join("tex-pkg");
    fs::create_dir_all(&deps).unwrap();
    fs::write(deps.join("main.tex"), "\\documentclass{article}\n").unwrap();

    let found = state.projects.scan_for_projects(&workspace, 4).unwrap();
    assert_eq!(found.len(), 2, "expected 2 projects, got: {found:?}");

    let names: Vec<&str> = found.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, vec!["Investigación", "paper-one"]);
    assert_eq!(
        found[0].main_file.as_ref().map(|m| m.as_str()),
        Some("memoria.tex")
    );
    assert_eq!(
        found[1].main_file.as_ref().map(|m| m.as_str()),
        Some("main.tex")
    );

    // Bulk add registers them in the project list.
    let paths: Vec<String> = found.into_iter().map(|p| p.path).collect();
    state.projects.add_projects(&paths).unwrap();
    let listed = state.projects.list();
    assert_eq!(listed.len(), 2);
}
