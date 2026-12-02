use crate::scan::{TokenKind, scan};

fn section_level(name: &str) -> Option<usize> {
    [
        "part",
        "chapter",
        "section",
        "subsection",
        "subsubsection",
        "paragraph",
        "subparagraph",
    ]
    .iter()
    .position(|section| *section == name)
}

/// Inclusive line pairs for foldable environments and sections.
pub fn fold_lines(source: &str) -> Vec<(u32, u32)> {
    let mut ranges = Vec::new();
    let mut environments = Vec::new();
    let mut sections = Vec::new();
    let mut add = |start, end| {
        if start < end {
            ranges.push((start, end));
        }
    };
    for token in scan(source) {
        match token.kind {
            TokenKind::Begin(name) => environments.push((name, token.line)),
            TokenKind::End(name) => {
                if environments.last().is_some_and(|(open, _)| *open == name) {
                    let depth = environments.len();
                    while sections.last().is_some_and(|&(_, _, scope)| scope >= depth) {
                        let (_, start, _) = sections.pop().unwrap();
                        add(start, token.line.saturating_sub(1));
                    }
                    let (_, start) = environments.pop().unwrap();
                    add(start, token.line);
                }
            }
            TokenKind::Command(name) => {
                if let Some(level) = section_level(name) {
                    let depth = environments.len();
                    while sections
                        .last()
                        .is_some_and(|&(rank, _, scope)| scope == depth && rank >= level)
                    {
                        let (_, start, _) = sections.pop().unwrap();
                        add(start, token.line.saturating_sub(1));
                    }
                    let marker = &source[token.end..];
                    let title_line = heading_end(marker, token.line);
                    sections.push((level, title_line, depth));
                }
            }
            _ => {}
        }
    }
    let last = source.split('\n').count() as u32;
    for (_, start, _) in sections {
        add(start, last);
    }
    ranges
}

/// The title may span lines. Keep all of it visible, including an optional short title.
fn heading_end(mut source: &str, mut line: u32) -> u32 {
    source = source.strip_prefix('*').unwrap_or(source);
    if let Some(after) = group_end(source, '[', ']') {
        line += source[..after].bytes().filter(|&b| b == b'\n').count() as u32;
        source = &source[after..];
    }
    if let Some(after) = group_end(source, '{', '}') {
        line += source[..after].bytes().filter(|&b| b == b'\n').count() as u32;
    }
    line
}

fn group_end(source: &str, open: char, close: char) -> Option<usize> {
    let trimmed = source.trim_start();
    if !trimmed.starts_with(open) {
        return None;
    }
    let mut depth = 0;
    let mut escaped = false;
    let mut comment = false;
    for (offset, ch) in trimmed.char_indices() {
        if comment {
            comment = ch != '\n';
        } else if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '%' {
            comment = true;
        } else if ch == open {
            depth += 1;
        } else if ch == close {
            depth -= 1;
            if depth == 0 {
                return Some(source.len() - trimmed.len() + offset + ch.len_utf8());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_nested_sections_and_environments_while_ignoring_comments_and_verbatim() {
        let source = r"\begin{document}
% \section{Comment}
\section*{First}
\subsection{Nested}
text
\begin{verbatim}
\section{Literal}
\end{verbatim}
\section[Short]{Long
title}
text
\end{document}";
        let mut ranges = fold_lines(source);
        ranges.sort_unstable();
        assert_eq!(ranges, vec![(1, 12), (3, 8), (4, 8), (6, 8), (10, 11)]);
    }
}
