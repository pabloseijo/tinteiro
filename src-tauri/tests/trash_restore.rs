use std::fs;
use std::sync::Arc;

use tempfile::tempdir;
use tinteiro_app::services::trash::TrashedReference;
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
fn trash_restore_permanent_delete_and_retention_policy() {
    let tmp = tempdir().unwrap();
    let state = make_state(tmp.path());

    let proj_keep = tmp.path().join("keep-disk");
    let proj_wipe = tmp.path().join("wipe-disk");
    fs::create_dir_all(&proj_keep).unwrap();
    fs::create_dir_all(&proj_wipe).unwrap();
    fs::write(proj_keep.join("main.tex"), "\\documentclass{article}\n").unwrap();
    fs::write(proj_wipe.join("main.tex"), "\\documentclass{article}\n").unwrap();

    let snap_keep = state.projects.open(proj_keep.to_str().unwrap()).unwrap();
    let snap_wipe = state.projects.open(proj_wipe.to_str().unwrap()).unwrap();

    // Trash moves project to Trash without deleting folder on disk.
    state
        .projects
        .trash_projects(std::slice::from_ref(&snap_keep.root))
        .unwrap();
    assert!(proj_keep.is_dir());
    let item = state
        .projects
        .list()
        .into_iter()
        .find(|p| p.path == snap_keep.root)
        .unwrap();
    assert!(item.trashed_at.is_some());

    // Restore brings it back.
    state
        .projects
        .restore_projects(std::slice::from_ref(&snap_keep.root))
        .unwrap();
    let item = state
        .projects
        .list()
        .into_iter()
        .find(|p| p.path == snap_keep.root)
        .unwrap();
    assert!(item.trashed_at.is_none());

    // Permanent delete with delete_folders = false keeps external folder on disk.
    state
        .projects
        .trash_projects(std::slice::from_ref(&snap_keep.root))
        .unwrap();
    state
        .projects
        .delete_projects_permanently(std::slice::from_ref(&snap_keep.root), false)
        .unwrap();
    assert!(proj_keep.is_dir());
    assert!(
        !state
            .projects
            .list()
            .iter()
            .any(|p| p.path == snap_keep.root)
    );

    // Permanent delete with delete_folders = true removes both record and folder.
    state
        .projects
        .delete_projects_permanently(std::slice::from_ref(&snap_wipe.root), true)
        .unwrap();
    assert!(!proj_wipe.exists());

    // Retention policy: 30-day purge removes expired records, disabled retention keeps them.
    state
        .trash
        .push_reference(TrashedReference {
            id: "ref-old".into(),
            key: "smith2020".into(),
            title: "Old Paper".into(),
            raw_bibtex: "@article{smith2020, title={Old Paper}}".into(),
            trashed_at: 100,
        })
        .unwrap();
    state
        .trash
        .push_reference(TrashedReference {
            id: "ref-new".into(),
            key: "jones2026".into(),
            title: "New Paper".into(),
            raw_bibtex: "@article{jones2026, title={New Paper}}".into(),
            trashed_at: 31 * 86_400,
        })
        .unwrap();

    // Disabled retention purges nothing.
    state.trash.set_retention(None).unwrap();
    assert_eq!(state.trash.purge_expired_at(32 * 86_400).unwrap(), 0);
    assert_eq!(state.trash.get().references.len(), 2);

    // 30-day retention purges only the expired entry.
    state.trash.set_retention(Some(30)).unwrap();
    assert_eq!(state.trash.purge_expired_at(32 * 86_400).unwrap(), 1);
    let remaining = state.trash.get().references;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, "ref-new");
}
