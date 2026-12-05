//! Integration tests for built-in and user LaTeX project templates.

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use tinteiro_app::error::ErrorCode;
use tinteiro_app::services::templates::TemplateService;

#[test]
fn populates_every_built_in_template_and_refuses_non_empty_targets() {
    let sandbox = TempDir::new().unwrap();
    let service = TemplateService::new(sandbox.path().join("user-templates"));
    let list = service.list();
    assert_eq!(list.len(), 12);

    for template in &list {
        assert!(!template.preview.is_empty(), "{}", template.id);
        assert!(!template.category.is_empty(), "{}", template.id);
        assert!(!template.description.is_empty(), "{}", template.id);
        let dest = sandbox.path().join(format!("proj-{}", template.id));
        service.populate(&template.id, &dest).unwrap();
        assert!(dest.join("main.tex").is_file(), "{}", template.id);
    }

    // Refuses a non-empty folder without touching existing content.
    let occupied = sandbox.path().join("occupied");
    fs::create_dir_all(&occupied).unwrap();
    fs::write(occupied.join("keep.tex"), "important").unwrap();
    let error = service.populate("blank", &occupied).unwrap_err();
    assert_eq!(error.code, ErrorCode::AlreadyExists);
    assert_eq!(
        fs::read_to_string(occupied.join("keep.tex")).unwrap(),
        "important"
    );
}

#[test]
fn discovers_and_copies_user_template_folders_while_skipping_hidden_files() {
    let sandbox = TempDir::new().unwrap();
    let user_dir = sandbox.path().join("templates");
    let custom = user_dir.join("My Thesis");
    fs::create_dir_all(custom.join("sections")).unwrap();
    fs::write(custom.join("main.tex"), "\\documentclass{book}\n").unwrap();
    fs::write(custom.join("sections").join("ch1.tex"), "\\chapter{One}\n").unwrap();
    fs::write(custom.join(".secret"), "ignored").unwrap();

    let service = TemplateService::new(user_dir);
    let list = service.list();
    let found = list.iter().find(|t| !t.built_in).unwrap();
    assert_eq!(found.id, "user:My Thesis");

    let dest = sandbox.path().join("1º Cuatri").join("Tesis ñ");
    service.populate(&found.id, Path::new(&dest)).unwrap();
    assert!(dest.join("main.tex").is_file());
    assert!(dest.join("sections").join("ch1.tex").is_file());
    assert!(!dest.join(".secret").exists());
}

#[test]
fn imports_local_folder_as_user_template_and_rejects_duplicates() {
    let sandbox = TempDir::new().unwrap();
    let source = sandbox.path().join("lab-starter");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("main.tex"), "\\documentclass{article}\n% lab\n").unwrap();

    let service = TemplateService::new(sandbox.path().join("templates"));
    let imported = service.import_local(&source, "Lab Starter").unwrap();
    assert_eq!(imported.id, "user:Lab Starter");
    assert!(!imported.built_in);
    assert!(imported.preview.contains("\\documentclass{article}"));

    let dup = service.import_local(&source, "Lab Starter").unwrap_err();
    assert_eq!(dup.code, ErrorCode::AlreadyExists);
}
