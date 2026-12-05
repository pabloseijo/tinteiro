//! Integration tests for local comments anchored to `.tex` files without modifying them.

use std::fs;
use std::sync::Arc;

use tempfile::TempDir;
use tinteiro_app::services::comments::CommentService;
use tinteiro_app::session::{Session, Sessions};
use tinteiro_core::paths::RelPath;

#[test]
fn comments_track_line_shifts_without_touching_tex_files() {
    let sandbox = TempDir::new().unwrap();
    let root = dunce::canonicalize(sandbox.path()).unwrap();
    let tex = root.join("main.tex");
    let original = (1..=12)
        .map(|i| format!("Line number {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&tex, &original).unwrap();

    let sessions = Arc::new(Sessions::default());
    sessions.insert(Arc::new(Session::new("p".into(), root.clone(), None)));
    let service = CommentService::new(sessions);

    let added = service
        .add(
            "p",
            &RelPath::new("main.tex").unwrap(),
            10,
            "Verify equation",
            None,
        )
        .unwrap();
    assert_eq!(added.line, 10);
    // `.tex` must remain byte-for-byte untouched.
    assert_eq!(fs::read_to_string(&tex).unwrap(), original);
    assert!(root.join(".tinteiro").join("comments.json").is_file());

    // Insert 5 lines at the top of `main.tex`.
    let shifted = format!("a\nb\nc\nd\ne\n{original}");
    fs::write(&tex, &shifted).unwrap();

    let listed = service.list("p").unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].line, 15);
    assert!(!listed[0].detached);

    service.toggle_resolved("p", &added.id).unwrap();
    assert!(service.list("p").unwrap()[0].resolved);

    service.delete("p", &added.id).unwrap();
    assert!(service.list("p").unwrap().is_empty());
}
