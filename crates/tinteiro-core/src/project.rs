//! What a project is made of: file kinds, names to skip, and root-document detection.
//! Listing the folder is I/O and belongs to the file service; this module judges names and text.

use serde::Serialize;
use ts_rs::TS;

use crate::paths::RelPath;
use crate::scan::{TokenKind, scan};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum FileKind {
    Tex,
    Bib,
    /// `.sty` and `.cls`
    Style,
    /// `.bst`
    BibStyle,
    Image,
    Pdf,
    Other,
}

pub fn classify(path: &RelPath) -> FileKind {
    let extension = path.extension().map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("tex") => FileKind::Tex,
        Some("bib") => FileKind::Bib,
        Some("sty" | "cls") => FileKind::Style,
        Some("bst") => FileKind::BibStyle,
        Some("png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "bmp" | "tif" | "tiff" | "eps") => {
            FileKind::Image
        }
        Some("pdf") => FileKind::Pdf,
        _ => FileKind::Other,
    }
}

/// Hidden files and folders (`.git`, `.tinteiro`, `.DS_Store`...) are not part of the project.
pub fn is_ignored(path: &RelPath) -> bool {
    path.components()
        .any(|component| component.starts_with('.'))
}

/// True when the source has a real `\documentclass`: not commented out, not in verbatim text.
pub fn has_documentclass(source: &str) -> bool {
    scan(source)
        .iter()
        .any(|token| token.kind == TokenKind::Command("documentclass"))
}

/// The files that can be compiled on their own. `main.tex` comes first, then the shallowest
/// files, then alphabetical order, so the answer does not depend on the order of `files`.
pub fn find_root_documents(files: &[(RelPath, &str)]) -> Vec<RelPath> {
    let mut roots: Vec<&RelPath> = files
        .iter()
        .filter(|(path, source)| {
            classify(path) == FileKind::Tex && !is_ignored(path) && has_documentclass(source)
        })
        .map(|(path, _)| path)
        .collect();
    roots.sort_by_key(|path| {
        (
            path.components().count(),
            path.file_name() != "main.tex",
            path.as_str().to_owned(),
        )
    });
    roots.into_iter().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).unwrap()
    }

    #[test]
    fn classifies_by_extension_ignoring_case() {
        let cases = [
            ("a.tex", FileKind::Tex),
            ("A.TEX", FileKind::Tex),
            ("refs.bib", FileKind::Bib),
            ("cvpr.sty", FileKind::Style),
            ("class.cls", FileKind::Style),
            ("style.bst", FileKind::BibStyle),
            ("figuras/a.PNG", FileKind::Image),
            ("a.jpeg", FileKind::Image),
            ("paper.pdf", FileKind::Pdf),
            ("notes.txt", FileKind::Other),
            ("Makefile", FileKind::Other),
            (".gitignore", FileKind::Other),
        ];
        for (name, expected) in cases {
            assert_eq!(classify(&path(name)), expected, "{name}");
        }
    }

    #[test]
    fn ignores_hidden_names_at_any_depth() {
        assert!(is_ignored(&path(".git/config")));
        assert!(is_ignored(&path("a/.tinteiro/comments.json")));
        assert!(is_ignored(&path(".DS_Store")));
        assert!(!is_ignored(&path("a/b.tex")));
    }

    #[test]
    fn a_document_class_is_found_with_options_and_whitespace() {
        assert!(has_documentclass("\\documentclass{article}"));
        assert!(has_documentclass("\\documentclass[11pt, a4paper]{article}"));
        assert!(has_documentclass("% header\n\\documentclass{x}"));
    }

    #[test]
    fn a_commented_or_verbatim_document_class_does_not_count() {
        assert!(!has_documentclass("% \\documentclass{article}"));
        assert!(!has_documentclass(
            "\\begin{verbatim}\\documentclass{x}\\end{verbatim}"
        ));
        assert!(!has_documentclass("\\verb|\\documentclass|"));
        assert!(!has_documentclass("\\input{other}"));
    }

    #[test]
    fn roots_put_main_first_then_shallow_then_alphabetical() {
        let doc = "\\documentclass{article}";
        let files = [
            (path("z.tex"), doc),
            (path("sub/main.tex"), doc),
            (path("main.tex"), doc),
            (path("a.tex"), doc),
            (path("part.tex"), "no class here"),
            (path("refs.bib"), doc),
            (path(".hidden/main.tex"), doc),
        ];
        let names: Vec<String> = find_root_documents(&files)
            .iter()
            .map(|p| p.as_str().to_owned())
            .collect();
        assert_eq!(names, ["main.tex", "a.tex", "z.tex", "sub/main.tex"]);
    }

    #[test]
    fn the_result_does_not_depend_on_input_order() {
        let doc = "\\documentclass{article}";
        let forward = [(path("a.tex"), doc), (path("main.tex"), doc)];
        let backward = [(path("main.tex"), doc), (path("a.tex"), doc)];
        assert_eq!(
            find_root_documents(&forward),
            find_root_documents(&backward)
        );
    }
}
