//! Pure byte-exact span projection over `scan` tokens for source-preserving visual editing.
//! Everything outside `\begin{document}...\end{document}` (when present), `%` comments,
//! `verbatim` environments, custom macros, and malformed constructs are left untouched as raw TeX.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::scan::{Token, TokenKind, scan};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum VisualKind {
    Heading,
    Bold,
    Italic,
    Code,
    ListItem,
    InlineMath,
    DisplayMath,
    Figure,
    Table,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TableCell {
    pub row: u32,
    pub col: u32,
    /// Byte offsets into the original source (`start` inclusive, `end` exclusive).
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VisualSpan {
    pub kind: VisualKind,
    /// Full outer byte range of the LaTeX construct (`start`..`end`).
    pub start: usize,
    pub end: usize,
    /// Inner content byte range (e.g., heading title or math body).
    pub inner_start: usize,
    pub inner_end: usize,
    /// Heading level (`1` = part/chapter, `2` = section, `3` = subsection, `4` = subsubsection).
    pub level: u8,
    /// Optional metadata (e.g. graphic path for `Figure`).
    pub meta: Option<String>,
    /// Cell descriptors for `Table` spans.
    pub cells: Vec<TableCell>,
}

/// Projects `source` into byte-exact visual spans. Toggling visual mode never mutates `source`.
pub fn project_visual_spans(source: &str) -> Vec<VisualSpan> {
    let tokens = scan(source);
    let (body_start, body_end) = document_token_range(&tokens);
    let mut spans = Vec::new();
    let mut list_depth = 0usize;
    let mut i = body_start;

    while i < body_end {
        match tokens[i].kind {
            TokenKind::Comment | TokenKind::Verbatim => {
                i += 1;
            }
            TokenKind::Begin(env) => {
                if matches!(env, "itemize" | "enumerate") {
                    list_depth += 1;
                    i += 1;
                } else if matches!(env, "equation" | "equation*" | "align" | "align*") {
                    if let Some((end_idx, end_byte)) =
                        find_matching_end(&tokens, i + 1, body_end, env)
                    {
                        spans.push(VisualSpan {
                            kind: VisualKind::DisplayMath,
                            start: tokens[i].start,
                            end: end_byte,
                            inner_start: tokens[i].end,
                            inner_end: tokens[end_idx].start,
                            level: 0,
                            meta: Some(env.to_owned()),
                            cells: Vec::new(),
                        });
                        i = end_idx + 1;
                    } else {
                        i += 1;
                    }
                } else if env == "tabular" {
                    if let Some((end_idx, end_byte)) =
                        find_matching_end(&tokens, i + 1, body_end, env)
                    {
                        // Skip the mandatory column spec `{...}` right after `\begin{tabular}`.
                        let mut body_idx = i + 1;
                        if let Some((_inner_s, _inner_e, next_idx)) =
                            read_braced_arg(source, &tokens, body_idx, end_idx)
                        {
                            body_idx = next_idx;
                        }
                        let inner_start = tokens.get(body_idx).map_or(tokens[i].end, |t| t.start);
                        let inner_end = tokens[end_idx].start;
                        let cells = parse_tabular_cells(
                            source,
                            &tokens[body_idx..end_idx],
                            inner_start,
                            inner_end,
                        );
                        spans.push(VisualSpan {
                            kind: VisualKind::Table,
                            start: tokens[i].start,
                            end: end_byte,
                            inner_start,
                            inner_end,
                            level: 0,
                            meta: None,
                            cells,
                        });
                        i = end_idx + 1;
                    } else {
                        i += 1;
                    }
                } else {
                    i += 1;
                }
            }
            TokenKind::End(env) => {
                if matches!(env, "itemize" | "enumerate") {
                    list_depth = list_depth.saturating_sub(1);
                }
                i += 1;
            }
            TokenKind::MathShift => {
                let delim = &source[tokens[i].start..tokens[i].end];
                if let Some(close_idx) = find_closing_math(&tokens, source, i + 1, body_end, delim)
                {
                    let kind = if delim == "$$" {
                        VisualKind::DisplayMath
                    } else {
                        VisualKind::InlineMath
                    };
                    spans.push(VisualSpan {
                        kind,
                        start: tokens[i].start,
                        end: tokens[close_idx].end,
                        inner_start: tokens[i].end,
                        inner_end: tokens[close_idx].start,
                        level: 0,
                        meta: None,
                        cells: Vec::new(),
                    });
                    i = close_idx + 1;
                } else {
                    i += 1;
                }
            }
            TokenKind::Command("[") => {
                if let Some(close_idx) = find_command(&tokens, i + 1, body_end, "]") {
                    spans.push(VisualSpan {
                        kind: VisualKind::DisplayMath,
                        start: tokens[i].start,
                        end: tokens[close_idx].end,
                        inner_start: tokens[i].end,
                        inner_end: tokens[close_idx].start,
                        level: 0,
                        meta: None,
                        cells: Vec::new(),
                    });
                    i = close_idx + 1;
                } else {
                    i += 1;
                }
            }
            TokenKind::Command(name) => {
                if let Some(level) = heading_level(name) {
                    if let Some((inner_start, inner_end, next_idx)) =
                        read_command_arg_skipping_star_and_opt(source, &tokens, i + 1, body_end)
                    {
                        spans.push(VisualSpan {
                            kind: VisualKind::Heading,
                            start: tokens[i].start,
                            end: tokens[next_idx - 1].end,
                            inner_start,
                            inner_end,
                            level,
                            meta: None,
                            cells: Vec::new(),
                        });
                        i = next_idx;
                        continue;
                    }
                } else if let Some(kind) = inline_format_kind(name) {
                    if let Some((inner_start, inner_end, next_idx)) =
                        read_braced_arg(source, &tokens, i + 1, body_end)
                    {
                        spans.push(VisualSpan {
                            kind,
                            start: tokens[i].start,
                            end: tokens[next_idx - 1].end,
                            inner_start,
                            inner_end,
                            level: 0,
                            meta: None,
                            cells: Vec::new(),
                        });
                        i = next_idx;
                        continue;
                    }
                } else if name == "includegraphics" {
                    if let Some((inner_start, inner_end, next_idx)) =
                        read_command_arg_skipping_star_and_opt(source, &tokens, i + 1, body_end)
                    {
                        let path = source[inner_start..inner_end].trim().to_owned();
                        spans.push(VisualSpan {
                            kind: VisualKind::Figure,
                            start: tokens[i].start,
                            end: tokens[next_idx - 1].end,
                            inner_start,
                            inner_end,
                            level: 0,
                            meta: Some(path),
                            cells: Vec::new(),
                        });
                        i = next_idx;
                        continue;
                    }
                } else if name == "item" && list_depth > 0 {
                    spans.push(VisualSpan {
                        kind: VisualKind::ListItem,
                        start: tokens[i].start,
                        end: tokens[i].end,
                        inner_start: tokens[i].start,
                        inner_end: tokens[i].end,
                        level: 0,
                        meta: None,
                        cells: Vec::new(),
                    });
                }
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    spans
}

/// Replaces the exact byte range `cell.start..cell.end` in `source` with `replacement`,
/// preserving all surrounding bytes, `%` comments, and CRLF/LF line endings bit-for-bit.
pub fn splice_table_cell(source: &str, cell: &TableCell, replacement: &str) -> Option<String> {
    if cell.start > cell.end
        || cell.end > source.len()
        || !source.is_char_boundary(cell.start)
        || !source.is_char_boundary(cell.end)
    {
        return None;
    }
    let mut out = String::with_capacity(source.len() - (cell.end - cell.start) + replacement.len());
    out.push_str(&source[..cell.start]);
    out.push_str(replacement);
    out.push_str(&source[cell.end..]);
    Some(out)
}

fn document_token_range(tokens: &[Token<'_>]) -> (usize, usize) {
    let start = tokens
        .iter()
        .position(|t| t.kind == TokenKind::Begin("document"))
        .map_or(0, |idx| idx + 1);
    let end = tokens
        .iter()
        .rposition(|t| t.kind == TokenKind::End("document"))
        .filter(|&idx| idx >= start)
        .unwrap_or(tokens.len());
    (start, end)
}

fn heading_level(name: &str) -> Option<u8> {
    match name {
        "part" | "chapter" => Some(1),
        "section" => Some(2),
        "subsection" => Some(3),
        "subsubsection" => Some(4),
        _ => None,
    }
}

fn inline_format_kind(name: &str) -> Option<VisualKind> {
    match name {
        "textbf" => Some(VisualKind::Bold),
        "emph" | "textit" => Some(VisualKind::Italic),
        "texttt" => Some(VisualKind::Code),
        _ => None,
    }
}

fn find_matching_end(
    tokens: &[Token<'_>],
    from: usize,
    limit: usize,
    env: &str,
) -> Option<(usize, usize)> {
    let mut depth = 1usize;
    for (offset, tok) in tokens[from..limit].iter().enumerate() {
        match tok.kind {
            TokenKind::Begin(name) if name == env => depth += 1,
            TokenKind::End(name) if name == env => {
                depth -= 1;
                if depth == 0 {
                    return Some((from + offset, tok.end));
                }
            }
            _ => {}
        }
    }
    None
}

fn find_closing_math(
    tokens: &[Token<'_>],
    source: &str,
    from: usize,
    limit: usize,
    delim: &str,
) -> Option<usize> {
    for (offset, tok) in tokens[from..limit].iter().enumerate() {
        if tok.kind == TokenKind::MathShift && &source[tok.start..tok.end] == delim {
            return Some(from + offset);
        }
    }
    None
}

fn find_command(tokens: &[Token<'_>], from: usize, limit: usize, name: &str) -> Option<usize> {
    for (offset, tok) in tokens[from..limit].iter().enumerate() {
        if tok.kind == TokenKind::Command(name) {
            return Some(from + offset);
        }
    }
    None
}

fn read_braced_arg(
    source: &str,
    tokens: &[Token<'_>],
    mut i: usize,
    limit: usize,
) -> Option<(usize, usize, usize)> {
    while i < limit
        && tokens[i].kind == TokenKind::Text
        && source[tokens[i].start..tokens[i].end]
            .bytes()
            .all(|b| b.is_ascii_whitespace())
    {
        i += 1;
    }
    if i >= limit || tokens[i].kind != TokenKind::BraceOpen {
        return None;
    }
    let inner_start = tokens[i].end;
    let mut depth = 1usize;
    i += 1;
    while i < limit {
        match tokens[i].kind {
            TokenKind::BraceOpen => depth += 1,
            TokenKind::BraceClose => {
                depth -= 1;
                if depth == 0 {
                    return Some((inner_start, tokens[i].start, i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn read_command_arg_skipping_star_and_opt(
    source: &str,
    tokens: &[Token<'_>],
    mut i: usize,
    limit: usize,
) -> Option<(usize, usize, usize)> {
    // Allow optional `*` and optional `[...]` before `{...}`.
    let mut bracket_depth = 0usize;
    while i < limit {
        match tokens[i].kind {
            TokenKind::BraceOpen if bracket_depth == 0 => {
                return read_braced_arg(source, tokens, i, limit);
            }
            TokenKind::Text => {
                let text = &source[tokens[i].start..tokens[i].end];
                for ch in text.chars() {
                    if bracket_depth > 0 {
                        if ch == '[' {
                            bracket_depth += 1;
                        } else if ch == ']' {
                            bracket_depth -= 1;
                        }
                    } else if ch == '[' {
                        bracket_depth = 1;
                    } else if !ch.is_whitespace() && ch != '*' {
                        return None;
                    }
                }
                i += 1;
            }
            TokenKind::Comment => return None,
            _ if bracket_depth > 0 => i += 1,
            _ => return None,
        }
    }
    None
}

fn parse_tabular_cells(
    source: &str,
    tokens: &[Token<'_>],
    inner_start: usize,
    inner_end: usize,
) -> Vec<TableCell> {
    let mut cells = Vec::new();
    let mut row = 0u32;
    let mut col = 0u32;
    let mut brace_depth = 0usize;
    let mut cell_start = inner_start;

    let push_cell = |cells: &mut Vec<TableCell>, r: u32, c: u32, start: usize, end: usize| {
        if start <= end && end <= source.len() {
            let slice = &source[start..end];
            let trimmed_start = start + (slice.len() - slice.trim_start().len());
            let trimmed_end = trimmed_start + slice.trim().len();
            if trimmed_start < trimmed_end {
                cells.push(TableCell {
                    row: r,
                    col: c,
                    start: trimmed_start,
                    end: trimmed_end,
                });
            }
        }
    };

    for tok in tokens {
        match tok.kind {
            TokenKind::BraceOpen => brace_depth += 1,
            TokenKind::BraceClose => brace_depth = brace_depth.saturating_sub(1),
            TokenKind::Comment => {
                // Comments end the visible cell slice before `%` and resume after the comment.
                if brace_depth == 0 {
                    push_cell(&mut cells, row, col, cell_start, tok.start);
                    cell_start = tok.end;
                }
            }
            TokenKind::Command("\\") if brace_depth == 0 => {
                push_cell(&mut cells, row, col, cell_start, tok.start);
                row += 1;
                col = 0;
                cell_start = tok.end;
            }
            TokenKind::Text if brace_depth == 0 => {
                let text = &source[tok.start..tok.end];
                for (offset, ch) in text.char_indices() {
                    if ch == '&' {
                        let amp_pos = tok.start + offset;
                        push_cell(&mut cells, row, col, cell_start, amp_pos);
                        col += 1;
                        cell_start = amp_pos + 1;
                    }
                }
            }
            _ => {}
        }
    }
    push_cell(&mut cells, row, col, cell_start, inner_end);
    cells
}
