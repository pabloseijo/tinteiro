//! Integration tests for zip export and safe zip import (including Zip Slip rejection).

use std::fs::{self, File};
use std::io::Write;

use tempfile::TempDir;
use tinteiro_app::error::ErrorCode;
use tinteiro_app::services::archive::{export_zip, import_zip};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

#[test]
fn exports_and_imports_project_while_skipping_hidden_files() {
    let sandbox = TempDir::new().unwrap();
    let src = sandbox.path().join("source");
    fs::create_dir_all(src.join("sections")).unwrap();
    fs::create_dir_all(src.join(".git")).unwrap();
    fs::create_dir_all(src.join(".tinteiro")).unwrap();
    fs::write(src.join("main.tex"), "\\documentclass{article}\n").unwrap();
    fs::write(src.join("sections").join("intro.tex"), "Hola ñandú\n").unwrap();
    fs::write(src.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(src.join(".tinteiro").join("dictionary.txt"), "word\n").unwrap();

    let archive = sandbox.path().join("project.zip");
    export_zip(&src, &archive).unwrap();

    let dest = sandbox.path().join("1º Cuatri").join("importado ñ");
    import_zip(&archive, &dest).unwrap();

    assert_eq!(
        fs::read_to_string(dest.join("main.tex")).unwrap(),
        "\\documentclass{article}\n"
    );
    assert_eq!(
        fs::read_to_string(dest.join("sections").join("intro.tex")).unwrap(),
        "Hola ñandú\n"
    );
    assert!(!dest.join(".git").exists());
    assert!(!dest.join(".tinteiro").exists());
}

#[test]
fn rejects_zip_slip_entries_and_non_empty_destinations() {
    let sandbox = TempDir::new().unwrap();
    let bad_zip = sandbox.path().join("evil.zip");
    {
        let mut writer = ZipWriter::new(File::create(&bad_zip).unwrap());
        writer
            .start_file("../escape.tex", SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"evil").unwrap();
        writer.finish().unwrap();
    }

    let dest = sandbox.path().join("target");
    let err = import_zip(&bad_zip, &dest).unwrap_err();
    assert_eq!(err.code, ErrorCode::OutsideProject);
    assert!(!sandbox.path().join("escape.tex").exists());

    // Non-empty destination is refused before reading the zip.
    let occupied = sandbox.path().join("occupied");
    fs::create_dir_all(&occupied).unwrap();
    fs::write(occupied.join("keep.tex"), "safe").unwrap();
    let err = import_zip(&bad_zip, &occupied).unwrap_err();
    assert_eq!(err.code, ErrorCode::AlreadyExists);
    assert_eq!(
        fs::read_to_string(occupied.join("keep.tex")).unwrap(),
        "safe"
    );
}
