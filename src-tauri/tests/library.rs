use std::fs;
use std::sync::Arc;

use tempfile::tempdir;
use tinteiro_app::state::{AppDirs, AppState};
use tinteiro_core::paths::RelPath;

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
fn library_duplicate_keys_zotero_refresh_trash_and_project_preservation() {
    let tmp = tempdir().unwrap();
    let state = make_state(tmp.path());

    // Add BibTeX with a duplicate key; second entry must be disambiguated.
    let first = state
        .library
        .add_bibtex(
            "@article{smith2024,\n  author = {Alice Smith},\n  title = {First Paper},\n  year = {2024}\n}\n",
            None,
        )
        .unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].key, "smith2024");
    assert_eq!(first[0].author, "Alice Smith");
    assert_eq!(first[0].year, "2024");

    let second = state
        .library
        .add_bibtex(
            "@article{smith2024,\n  author = {Bob Smith},\n  title = {Second Paper},\n  year = {2025}\n}\n",
            None,
        )
        .unwrap();
    assert_eq!(second[0].key, "smith2024-2");
    assert!(second[0].raw_bibtex.contains("smith2024-2"));

    // Export round-trip
    let exported = tmp.path().join("exported.bib");
    state.library.export_bibtex_file(&exported).unwrap();
    let exported_text = fs::read_to_string(&exported).unwrap();
    assert!(exported_text.contains("smith2024-2"));

    // Zotero export-based refresh adds and updates Zotero items without touching manual entries.
    let zotero_bib = tmp.path().join("zotero.bib");
    fs::write(
        &zotero_bib,
        "@inproceedings{zot2026,\n  author = {Carol},\n  title = {Draft},\n  year = {2026}\n}\n",
    )
    .unwrap();
    state
        .library
        .set_zotero_export_path(Some(zotero_bib.to_string_lossy().into_owned()))
        .unwrap();
    let after_first_sync = state.library.refresh_zotero().unwrap();
    assert_eq!(after_first_sync.references.len(), 3);

    fs::write(
        &zotero_bib,
        "@inproceedings{zot2026,\n  author = {Carol},\n  title = {Published},\n  year = {2026}\n}\n",
    )
    .unwrap();
    let after_second_sync = state.library.refresh_zotero().unwrap();
    assert_eq!(after_second_sync.references.len(), 3);
    assert_eq!(
        after_second_sync
            .references
            .iter()
            .find(|r| r.key == "zot2026")
            .unwrap()
            .title,
        "Published"
    );

    // Insert citation into a project's references.bib, then remove the item from the library:
    // the project's bibliography file must remain intact.
    let proj_dir = tmp.path().join("paper");
    fs::create_dir_all(&proj_dir).unwrap();
    fs::write(proj_dir.join("main.tex"), "\\documentclass{article}\n").unwrap();
    let snap = state.projects.open(proj_dir.to_str().unwrap()).unwrap();
    let bib_rel = RelPath::new("references.bib").unwrap();

    let key = state
        .library
        .ensure_project_entry(&snap.id, &bib_rel, &first[0].id)
        .unwrap();
    assert_eq!(key, "smith2024");
    let proj_bib_before = fs::read_to_string(proj_dir.join("references.bib")).unwrap();
    assert!(proj_bib_before.contains("First Paper"));

    // Move reference to Trash and verify project .bib is preserved.
    state
        .library
        .remove_to_trash(&first[0].id, &state.trash)
        .unwrap();
    assert_eq!(state.library.list().references.len(), 2);
    assert_eq!(state.trash.get().references.len(), 1);
    assert_eq!(
        fs::read_to_string(proj_dir.join("references.bib")).unwrap(),
        proj_bib_before
    );

    // Restore from Trash brings it back to the library.
    let restored = state
        .trash
        .restore_reference(&first[0].id)
        .unwrap()
        .unwrap();
    state.library.restore_trashed(restored).unwrap();
    assert_eq!(state.library.list().references.len(), 3);
}
