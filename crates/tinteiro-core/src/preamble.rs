//! Pure preamble extraction and structural hashing for fast incremental LaTeX builds.
//! When only body prose changes (and neither the preamble nor cross-references/citations/includes
//! changed), engines can run a single warm pass without redundant BibTeX or cross-reference reruns.

use sha2::{Digest, Sha256};

use crate::scan::{Token, TokenKind, scan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreambleAnalysis {
    /// Hex SHA-256 of the preamble (everything up to `\begin{document}`), if present.
    pub preamble_hash: Option<String>,
    /// Hex SHA-256 of the preamble plus all structural commands (`\label`, `\ref`, `\cite`, `\input`, etc.).
    pub structural_hash: String,
    /// Whether the preamble is self-contained and safe to precompile into a `.fmt` file.
    pub cacheable: bool,
}

const STRUCTURAL_COMMANDS: &[&str] = &[
    "label",
    "ref",
    "eqref",
    "cref",
    "Cref",
    "pageref",
    "cite",
    "citep",
    "citet",
    "autocite",
    "parencite",
    "textcite",
    "nocite",
    "bibliography",
    "bibliographystyle",
    "addbibresource",
    "input",
    "include",
    "tableofcontents",
    "listoffigures",
    "listoftables",
    "part",
    "chapter",
    "section",
    "subsection",
    "subsubsection",
];

/// Analyses `source` (and optional extra hashes such as `.bib` file hashes) to produce
/// deterministic preamble and structural hashes.
pub fn analyse_structure(source: &str, extra_hashes: &[&str]) -> PreambleAnalysis {
    let tokens = scan(source);
    let doc_idx = tokens
        .iter()
        .position(|t| t.kind == TokenKind::Begin("document"));

    let mut structural = Sha256::new();
    let (preamble_hash, cacheable) = if let Some(idx) = doc_idx {
        let preamble_end = tokens[idx].start;
        let preamble_slice = &source[..preamble_end];
        let mut p_hasher = Sha256::new();
        p_hasher.update(preamble_slice.as_bytes());
        let p_hex = hex_digest(p_hasher.finalize());
        structural.update(b"P:");
        structural.update(p_hex.as_bytes());

        let has_documentclass = tokens[..idx]
            .iter()
            .any(|t| t.kind == TokenKind::Command("documentclass"));
        let has_dynamic = tokens[..idx].iter().any(|t| {
            matches!(
                t.kind,
                TokenKind::Command("input" | "include" | "write18" | "openin" | "openout")
            )
        });
        (Some(p_hex), has_documentclass && !has_dynamic)
    } else {
        (None, false)
    };

    let body_start = doc_idx.map_or(0, |i| i + 1);
    let mut i = body_start;
    while i < tokens.len() {
        if let TokenKind::Command(name) = tokens[i].kind
            && STRUCTURAL_COMMANDS.contains(&name)
        {
            structural.update(b"\nC:");
            structural.update(name.as_bytes());
            if let Some((arg_slice, next_idx)) = read_braced_slice(source, &tokens, i + 1) {
                structural.update(b"{");
                structural.update(arg_slice.as_bytes());
                structural.update(b"}");
                i = next_idx;
                continue;
            }
        }
        i += 1;
    }

    for extra in extra_hashes {
        structural.update(b"\nE:");
        structural.update(extra.as_bytes());
    }

    PreambleAnalysis {
        preamble_hash,
        structural_hash: hex_digest(structural.finalize()),
        cacheable,
    }
}

fn read_braced_slice<'a>(
    source: &'a str,
    tokens: &[Token<'_>],
    mut i: usize,
) -> Option<(&'a str, usize)> {
    while i < tokens.len() && tokens[i].kind == TokenKind::Text {
        let text = &source[tokens[i].start..tokens[i].end];
        if text.chars().all(|c| c.is_whitespace() || c == '*') {
            i += 1;
        } else {
            return None;
        }
    }
    if i >= tokens.len() || tokens[i].kind != TokenKind::BraceOpen {
        return None;
    }
    let start = tokens[i].end;
    let mut depth = 1usize;
    i += 1;
    while i < tokens.len() {
        match tokens[i].kind {
            TokenKind::BraceOpen => depth += 1,
            TokenKind::BraceClose => {
                depth -= 1;
                if depth == 0 {
                    return Some((&source[start..tokens[i].start], i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn hex_digest(bytes: impl AsRef<[u8]>) -> String {
    bytes.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_prose_edits_keep_structural_hash_identical() {
        let v1 = "\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n\\section{Intro}\nHello world.\n\\end{document}\n";
        let v2 = "\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n\\section{Intro}\nHello world with much more prose and $x^2 + 1$.\n\\end{document}\n";
        let a1 = analyse_structure(v1, &[]);
        let a2 = analyse_structure(v2, &[]);
        assert!(a1.cacheable);
        assert_eq!(a1.preamble_hash, a2.preamble_hash);
        assert_eq!(a1.structural_hash, a2.structural_hash);
    }

    #[test]
    fn label_cite_or_preamble_changes_invalidate_structural_hash() {
        let base = "\\documentclass{article}\n\\begin{document}\n\\section{Intro}\nText.\n\\end{document}\n";
        let with_cite = "\\documentclass{article}\n\\begin{document}\n\\section{Intro}\nText \\cite{knuth}.\n\\end{document}\n";
        let with_pkg = "\\documentclass{article}\n\\usepackage{graphicx}\n\\begin{document}\n\\section{Intro}\nText.\n\\end{document}\n";

        let a_base = analyse_structure(base, &[]);
        let a_cite = analyse_structure(with_cite, &[]);
        let a_pkg = analyse_structure(with_pkg, &[]);

        assert_ne!(a_base.structural_hash, a_cite.structural_hash);
        assert_ne!(a_base.structural_hash, a_pkg.structural_hash);
        assert_ne!(a_base.preamble_hash, a_pkg.preamble_hash);
    }
}
