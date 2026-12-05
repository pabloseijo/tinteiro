use std::fs;
use std::path::Path;

use tinteiro_core::visual::{VisualKind, project_visual_spans, splice_table_cell};

#[test]
fn projects_headings_formatting_math_figures_and_tables_with_exact_bytes() {
    let source = concat!(
        "\\documentclass{article}\r\n",
        "\\newcommand{\\mycustom}[1]{\\textbf{#1}}\r\n",
        "\\begin{document}\r\n",
        "% \\section{Commented out}\r\n",
        "\\section*{Introduction}\r\n",
        "We use \\textbf{bold}, \\emph{italic}, \\texttt{code}, and $E=mc^2$.\r\n",
        "$$a^2 + b^2 = c^2$$\r\n",
        "\\begin{itemize}\r\n",
        "  \\item First\r\n",
        "\\end{itemize}\r\n",
        "\\includegraphics[width=0.5\\textwidth]{fig/plot.pdf}\r\n",
        "\\begin{tabular}{ll}\r\n",
        "A & B \\\\ % row 0 comment\r\n",
        "C & D \\\\\r\n",
        "\\end{tabular}\r\n",
        "\\mycustom{untouched}\r\n",
        "\\begin{verbatim}\r\n",
        "\\section{Not a heading}\r\n",
        "\\end{verbatim}\r\n",
        "\\end{document}\r\n",
    );

    let spans = project_visual_spans(source);
    assert!(
        spans.iter().any(|s| s.kind == VisualKind::Heading
            && &source[s.inner_start..s.inner_end] == "Introduction")
    );
    assert!(
        spans
            .iter()
            .any(|s| s.kind == VisualKind::Bold && &source[s.inner_start..s.inner_end] == "bold")
    );
    assert!(
        spans.iter().any(
            |s| s.kind == VisualKind::Italic && &source[s.inner_start..s.inner_end] == "italic"
        )
    );
    assert!(
        spans
            .iter()
            .any(|s| s.kind == VisualKind::Code && &source[s.inner_start..s.inner_end] == "code")
    );
    assert!(spans.iter().any(
        |s| s.kind == VisualKind::InlineMath && &source[s.inner_start..s.inner_end] == "E=mc^2"
    ));
    assert!(spans.iter().any(|s| s.kind == VisualKind::DisplayMath
        && &source[s.inner_start..s.inner_end] == "a^2 + b^2 = c^2"));
    assert!(spans.iter().any(|s| s.kind == VisualKind::ListItem));
    assert!(
        spans
            .iter()
            .any(|s| s.kind == VisualKind::Figure && s.meta.as_deref() == Some("fig/plot.pdf"))
    );

    // Preamble, comments, custom macros, and verbatim are never projected as headings.
    assert!(
        !spans.iter().any(|s| s.kind == VisualKind::Heading
            && &source[s.inner_start..s.inner_end] == "Commented out")
    );
    assert!(
        !spans.iter().any(|s| s.kind == VisualKind::Heading
            && &source[s.inner_start..s.inner_end] == "Not a heading")
    );

    // Table cell splicing preserves CRLF and `% row 0 comment` bit-for-bit.
    let table = spans
        .iter()
        .find(|s| s.kind == VisualKind::Table)
        .expect("table span");
    let cell_b = table
        .cells
        .iter()
        .find(|c| c.row == 0 && c.col == 1)
        .expect("cell (0,1)");
    assert_eq!(&source[cell_b.start..cell_b.end], "B");
    let edited = splice_table_cell(source, cell_b, "Beta").unwrap();
    assert!(edited.contains("A & Beta \\\\ % row 0 comment\r\n"));
    assert!(edited.contains("\\mycustom{untouched}\r\n"));
}

#[test]
fn unclosed_braces_and_all_project_fixtures_produce_valid_in_bounds_spans() {
    let malformed =
        "\\begin{document}\n\\section{Unclosed\n$x + 1\n\\textbf{broken\n\\end{document}";
    let malformed_spans = project_visual_spans(malformed);
    assert!(malformed_spans.is_empty());

    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("tests")
        .join("projects");
    visit_tex_files(&fixtures, &mut |path| {
        if let Ok(source) = fs::read_to_string(path) {
            let spans = project_visual_spans(&source);
            for span in spans {
                assert!(span.start <= span.end && span.end <= source.len());
                assert!(span.inner_start <= span.inner_end && span.inner_end <= source.len());
                assert!(source.is_char_boundary(span.start));
                assert!(source.is_char_boundary(span.end));
                assert!(source.is_char_boundary(span.inner_start));
                assert!(source.is_char_boundary(span.inner_end));
            }
        }
    });
}

fn visit_tex_files(dir: &Path, f: &mut impl FnMut(&Path)) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                visit_tex_files(&path, f);
            } else if path.extension().and_then(|e| e.to_str()) == Some("tex") {
                f(&path);
            }
        }
    }
}
