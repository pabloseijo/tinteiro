//! Prose ranges in LaTeX source, with positions suitable for CodeMirror (UTF-16).

use unicode_segmentation::UnicodeSegmentation;

use crate::index::{group_end, skip_trivia};
use crate::scan::{Token, TokenKind, scan};

pub fn words(source: &str) -> Vec<(u32, u32, &str)> {
    let tokens = scan(source);
    let mut skipped = 0;
    let mut math = None;
    let mut counted = 0;
    let mut utf16 = 0;
    let mut words = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.end <= skipped {
            continue;
        }
        let value = &source[token.start..token.end];
        if let Some(close) = math {
            if value == close {
                math = None;
            }
            continue;
        }
        match token.kind {
            TokenKind::MathShift => math = Some(value),
            TokenKind::Begin(env) if is_math_environment(env) => {
                skipped = tokens[index + 1..]
                    .iter()
                    .find(|next| next.kind == TokenKind::End(env))
                    .map_or(source.len(), |end| end.end);
            }
            TokenKind::Begin(env) => {
                if let Some(count) = hidden_environment_arguments(env) {
                    skipped = arguments_end(source, &tokens, token.end, count);
                }
            }
            TokenKind::Command("(") => math = Some(r"\)"),
            TokenKind::Command("[") => math = Some(r"\]"),
            TokenKind::Command(command) => {
                if let Some(count) = hidden_arguments(command) {
                    skipped = arguments_end(source, &tokens, token.end, count);
                }
            }
            TokenKind::Text => {
                let start = skipped.max(token.start);
                for (offset, word) in source[start..token.end].unicode_word_indices() {
                    if !word.chars().any(char::is_alphabetic) || word.chars().any(char::is_numeric)
                    {
                        continue;
                    }
                    let at = start + offset;
                    utf16 += source[counted..at].encode_utf16().count() as u32;
                    counted = at + word.len();
                    let end = utf16 + word.encode_utf16().count() as u32;
                    words.push((utf16, end, word));
                    utf16 = end;
                }
            }
            _ => {}
        }
    }
    words
}

fn is_math_environment(name: &str) -> bool {
    matches!(
        name.trim_end_matches('*'),
        "math"
            | "displaymath"
            | "equation"
            | "align"
            | "alignat"
            | "aligned"
            | "alignedat"
            | "gather"
            | "gathered"
            | "multline"
            | "flalign"
            | "split"
            | "eqnarray"
            | "cases"
            | "matrix"
            | "pmatrix"
            | "bmatrix"
            | "vmatrix"
            | "Vmatrix"
            | "Bmatrix"
    )
}

fn hidden_arguments(command: &str) -> Option<usize> {
    Some(match command {
        "hyperref" => 0,
        "setcounter" | "setlength" | "addtocounter" | "addtolength" => 2,
        "cites" | "Cites" | "parencites" | "Parencites" | "textcites" | "Textcites"
        | "autocites" | "Autocites" | "footcites" | "Footcites" | "smartcites" | "Smartcites" => {
            usize::MAX
        }
        "href" | "url" | "path" | "label" | "ref" | "eqref" | "autoref" | "pageref" | "cref"
        | "Cref" | "vref" | "input" | "include" | "includeonly" | "includegraphics"
        | "bibliography" | "bibliographystyle" | "addbibresource" | "documentclass"
        | "usepackage" | "RequirePackage" | "bibitem" | "nocite" | "parencite" | "textcite"
        | "Parencite" | "Textcite" | "autocite" | "Autocite" | "footcite" | "Footcite"
        | "smartcite" | "Smartcite" | "hspace" | "vspace" | "ensuremath" => 1,
        name if name.starts_with("cite") || name.starts_with("Cite") => 1,
        _ => return None,
    })
}

/// Arguments that are layout, not prose. A theorem's optional title stays visible.
fn hidden_environment_arguments(name: &str) -> Option<usize> {
    Some(match name {
        "figure" | "figure*" | "table" | "table*" => 0,
        "tabular" | "array" | "longtable" | "minipage" => 1,
        "tabular*" | "tabularx" | "tabulary" => 2,
        _ => return None,
    })
}

fn arguments_end(source: &str, tokens: &[Token<'_>], mut end: usize, mut groups: usize) -> usize {
    if source.as_bytes().get(end) == Some(&b'*') {
        end += 1;
    }
    loop {
        let at = skip_trivia(source, end);
        let braced = match source.as_bytes().get(at) {
            Some(b'[') => false,
            Some(b'{') if groups > 0 => {
                groups -= 1;
                true
            }
            _ => return end,
        };
        let Some(close) = group_end(source, tokens, at, braced) else {
            return source.len();
        };
        end = close + 1;
        if braced && groups == 0 {
            return end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_visible_words_and_utf16_positions_outside_latex_syntax() {
        let text = concat!(
            "😀 edición \\textbf{galega} $maths$ \\[matriz\\] ",
            "\\begin{align*} superscript \\end{align*} \\citep[p.~2]{somekey} \\label{tag} ",
            "\\href{https://example.org}{visible words} \\verb|code| % ignored\n",
            "\\includegraphics[width=6cm]{filename} \\ensuremath{othermath} ",
            "\\Textcites{onekey}[page]{secondkey} l'esprit fin ",
            "\\begin{table}[htbp] \\begin{tabularx}{\\linewidth}{lX} cell \\end{tabularx} ",
            "\\begin{theorem}[Bound] \\end{theorem}"
        );
        let tokens = words(text);
        assert_eq!(
            tokens.iter().map(|(_, _, word)| *word).collect::<Vec<_>>(),
            [
                "edición", "galega", "visible", "words", "l'esprit", "fin", "cell", "Bound"
            ]
        );
        assert_eq!(tokens[0], (3, 10, "edición"));
        let utf16: Vec<_> = text.encode_utf16().collect();
        for (start, end, word) in tokens {
            assert_eq!(
                String::from_utf16(&utf16[start as usize..end as usize]).unwrap(),
                word
            );
        }
    }
}
