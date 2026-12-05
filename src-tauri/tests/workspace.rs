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
fn archive_tag_duplicate_and_export_projects() {
    let tmp = tempdir().unwrap();
    let state = make_state(tmp.path());

    let proj_a = tmp.path().join("paper-a");
    let proj_b = tmp.path().join("paper-b");
    fs::create_dir_all(&proj_a).unwrap();
    fs::create_dir_all(&proj_b).unwrap();
    fs::write(proj_a.join("main.tex"), "\\documentclass{article}\n").unwrap();
    fs::write(proj_a.join("main.pdf"), b"%PDF-1.4\n").unwrap();
    fs::write(proj_b.join("main.tex"), "\\documentclass{article}\n").unwrap();

    let snap_a = state.projects.open(proj_a.to_str().unwrap()).unwrap();
    let snap_b = state.projects.open(proj_b.to_str().unwrap()).unwrap();
    let paths = vec![snap_a.root.clone(), snap_b.root.clone()];

    // Bulk tag & deduplication
    state.projects.add_tag(&paths, "  Thesis ").unwrap();
    state.projects.add_tag(&paths, "thesis").unwrap();
    state
        .projects
        .add_tag(std::slice::from_ref(&snap_a.root), "Draft")
        .unwrap();

    let list = state.projects.list();
    let item_a = list.iter().find(|p| p.path == snap_a.root).unwrap();
    assert_eq!(item_a.tags, vec!["Draft", "Thesis"]);
    assert!(item_a.last_modified > 0);

    // Remove tag
    state.projects.remove_tag(&snap_a.root, "draft").unwrap();
    let list = state.projects.list();
    let item_a = list.iter().find(|p| p.path == snap_a.root).unwrap();
    assert_eq!(item_a.tags, vec!["Thesis"]);

    // Bulk archive & unarchive
    state.projects.set_archived(&paths, true).unwrap();
    assert!(state.projects.list().iter().all(|p| p.archived));
    state
        .projects
        .set_archived(std::slice::from_ref(&snap_a.root), false)
        .unwrap();
    let list = state.projects.list();
    assert!(
        !list
            .iter()
            .find(|p| p.path == snap_a.root)
            .unwrap()
            .archived
    );
    assert!(
        list.iter()
            .find(|p| p.path == snap_b.root)
            .unwrap()
            .archived
    );

    // Origin
    state
        .projects
        .set_origin(&snap_b.root, Some("imported".to_owned()))
        .unwrap();
    assert_eq!(
        state
            .projects
            .list()
            .iter()
            .find(|p| p.path == snap_b.root)
            .unwrap()
            .origin
            .as_deref(),
        Some("imported")
    );

    // Duplicate project refuses non-empty folder, succeeds on new folder
    assert!(state.projects.duplicate(&snap_a.root, &proj_b).is_err());
    let copy_dir = tmp.path().join("paper-a-copy");
    let copy = state.projects.duplicate(&snap_a.root, &copy_dir).unwrap();
    assert!(copy_dir.join("main.tex").is_file());
    assert_eq!(copy.tags, vec!["Thesis"]);

    // Direct export zip & pdf from workspace
    let zip_out = tmp.path().join("out.zip");
    state
        .projects
        .export_project_zip(&snap_a.root, &zip_out)
        .unwrap();
    assert!(zip_out.is_file());

    let pdf_out = tmp.path().join("out.pdf");
    state
        .projects
        .export_project_pdf(&snap_a.root, &pdf_out)
        .unwrap();
    assert_eq!(fs::read(&pdf_out).unwrap(), b"%PDF-1.4\n");
}
