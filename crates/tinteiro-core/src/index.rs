//! A static index of project source files. The outline walks literal includes in source order.
use std::collections::{BTreeMap, HashSet};

use serde::Serialize;
use ts_rs::TS;

use crate::bib::BibEntry;
use crate::paths::RelPath;
use crate::scan::{Token, TokenKind, scan};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct OutlineEntry {
    pub file: RelPath,
    pub line: u32,
    pub level: u8,
    pub title: String,
    /// Words from this heading to the next one, subsections excluded.
    pub words: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct IndexReference {
    pub file: RelPath,
    pub line: u32,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct IncludeReference {
    pub source: IndexReference,
    pub target: Option<RelPath>,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ProjectIndex {
    pub outline: Vec<OutlineEntry>,
    pub labels: Vec<IndexReference>,
    pub citations: Vec<IndexReference>,
    pub graphics: Vec<IndexReference>,
    pub includes: Vec<IncludeReference>,
    pub bibliography: Vec<BibEntry>,
    /// Words in the document body, following includes from the main file.
    pub words: u32,
}

#[derive(Clone, Copy)]
enum Kind {
    Section(u8),
    Include,
    Label,
    Citation,
    Graphic,
}

struct Record {
    kind: Kind,
    line: u32,
    value: String,
    /// Words of the document body between the previous record and this one.
    words: u32,
}

/// Parsed once per source revision. Project traversal reuses these records.
pub struct FileIndex {
    records: Vec<Record>,
    /// Words of the document body after the last record.
    trailing: u32,
}

impl FileIndex {
    pub fn parse(source: &str) -> Self {
        let tokens = scan(source);
        // The preamble is not counted: words start after `\begin{document}` when the file has one.
        let body = tokens
            .iter()
            .find(|token| token.kind == TokenKind::Begin("document"))
            .map_or(0, |token| token.end);
        let mut words = crate::spelling::words(source)
            .into_iter()
            .map(|(_, _, word)| word.as_ptr() as usize - source.as_ptr() as usize)
            .filter(|&at| at >= body)
            .peekable();
        let mut count_until = |end: usize| {
            let mut count = 0;
            while words.next_if(|&at| at < end).is_some() {
                count += 1;
            }
            count
        };
        let mut records = Vec::new();
        let mut depth = 0usize;
        let mut consumed = 0;
        let mut stop = source.len();
        for token in &tokens {
            if token.start < consumed {
                continue;
            }
            match token.kind {
                TokenKind::BraceOpen => depth += 1,
                TokenKind::BraceClose => depth = depth.saturating_sub(1),
                TokenKind::End("document") | TokenKind::Command("endinput") if depth == 0 => {
                    stop = token.start;
                    break;
                }
                TokenKind::Command(name) if depth == 0 => {
                    if let Some((kind, value, end)) =
                        parse_command(name, source, &tokens, token.end)
                    {
                        records.push(Record {
                            kind,
                            line: token.line,
                            value,
                            words: count_until(token.start),
                        });
                        consumed = end;
                    }
                }
                _ => {}
            }
        }
        let trailing = count_until(stop);
        Self { records, trailing }
    }
}

impl ProjectIndex {
    pub fn build<'a>(main: Option<&RelPath>, files: &BTreeMap<&'a RelPath, &'a FileIndex>) -> Self {
        let mut result = Self::default();
        for (file, index) in files {
            for record in &index.records {
                let reference = || IndexReference {
                    file: (*file).clone(),
                    line: record.line,
                    value: record.value.clone(),
                };
                match record.kind {
                    Kind::Section(_) => {}
                    Kind::Include => result.includes.push(IncludeReference {
                        source: reference(),
                        target: resolve_include(files, &record.value),
                    }),
                    Kind::Label => result.labels.push(reference()),
                    Kind::Citation => result.citations.extend(
                        record
                            .value
                            .split(',')
                            .map(str::trim)
                            .filter(|key| !key.is_empty() && *key != "*")
                            .map(|key| IndexReference {
                                value: key.to_owned(),
                                ..reference()
                            }),
                    ),
                    Kind::Graphic => result.graphics.push(reference()),
                }
            }
        }

        let mut seen = HashSet::new();
        let mut stack = Vec::new();
        if let Some(file) = main
            && let Some((&file, index)) = files.get_key_value(file)
        {
            seen.insert(file.clone());
            stack.push((file, index.records.iter(), index.trailing));
        }
        let add = |result: &mut Self, words| {
            result.words += words;
            if let Some(section) = result.outline.last_mut() {
                section.words += words;
            }
        };
        while let Some((file, records, trailing)) = stack.last_mut() {
            let Some(record) = records.next() else {
                let trailing = *trailing;
                stack.pop();
                add(&mut result, trailing);
                continue;
            };
            add(&mut result, record.words);
            match record.kind {
                Kind::Section(level) => result.outline.push(OutlineEntry {
                    file: (*file).clone(),
                    line: record.line,
                    level,
                    title: record.value.clone(),
                    words: 0,
                }),
                Kind::Include => {
                    if let Some(target) = resolve_include(files, &record.value)
                        && seen.insert(target.clone())
                        && let Some((&path, index)) = files.get_key_value(&target)
                    {
                        stack.push((path, index.records.iter(), index.trailing));
                    }
                }
                _ => {}
            }
        }
        result
    }
}

fn resolve_include(files: &BTreeMap<&RelPath, &FileIndex>, value: &str) -> Option<RelPath> {
    let path = RelPath::new(value.trim_matches('"')).ok()?;
    if path
        .extension()
        .is_none_or(|ext| !ext.eq_ignore_ascii_case("tex"))
        && let Ok(with_ext) = RelPath::new(&format!("{path}.tex"))
        && files.contains_key(&with_ext)
    {
        return Some(with_ext);
    }
    files.contains_key(&path).then_some(path)
}

fn parse_command(
    name: &str,
    source: &str,
    tokens: &[Token<'_>],
    end: usize,
) -> Option<(Kind, String, usize)> {
    let (kind, options) = match name {
        "part" => (Kind::Section(0), 1),
        "chapter" => (Kind::Section(1), 1),
        "section" => (Kind::Section(2), 1),
        "subsection" => (Kind::Section(3), 1),
        "subsubsection" => (Kind::Section(4), 1),
        "input" | "include" => (Kind::Include, 0),
        "label" => (Kind::Label, 0),
        "cite" | "citep" | "citet" | "citealt" | "citealp" | "textcite" | "parencite"
        | "autocite" | "footcite" | "nocite" => (Kind::Citation, 2),
        "includegraphics" => (Kind::Graphic, 1),
        _ => return None,
    };
    let mut at = skip_trivia(source, end);
    if options > 0 && source.as_bytes().get(at) == Some(&b'*') {
        at = skip_trivia(source, at + 1);
    }
    for _ in 0..options {
        if source.as_bytes().get(at) != Some(&b'[') {
            break;
        }
        at = skip_trivia(source, group_end(source, tokens, at, false)? + 1);
    }
    let (value, end) = if source.as_bytes().get(at) == Some(&b'{') {
        let close = group_end(source, tokens, at, true)?;
        (without_comments(source, tokens, at + 1, close), close + 1)
    } else if name == "input" {
        let tail = &source[at..];
        let length = if let Some(quoted) = tail.strip_prefix('"') {
            quoted.find('"')?.checked_add(2)?
        } else {
            tail.find(|c: char| c.is_whitespace() || matches!(c, '%' | '{' | '}' | '\\'))
                .unwrap_or(tail.len())
        };
        (tail[..length].to_owned(), at + length)
    } else {
        return None;
    };
    let value = match kind {
        Kind::Section(_) => value.split_whitespace().collect::<Vec<_>>().join(" "),
        _ => value.trim().to_owned(),
    };
    (!value.is_empty()).then_some((kind, value, end))
}

pub(crate) fn skip_trivia(source: &str, at: usize) -> usize {
    let mut tail = &source[at..];
    loop {
        tail = tail.trim_start();
        if !tail.starts_with('%') {
            return source.len() - tail.len();
        }
        tail = tail.find('\n').map_or("", |line_end| &tail[line_end + 1..]);
    }
}

pub(crate) fn group_end(
    source: &str,
    tokens: &[Token<'_>],
    at: usize,
    braced: bool,
) -> Option<usize> {
    let mut braces = 0usize;
    for token in &tokens[tokens.partition_point(|token| token.end <= at)..] {
        match token.kind {
            TokenKind::BraceOpen => braces += 1,
            TokenKind::BraceClose => {
                braces = braces.checked_sub(1)?;
                if braced && braces == 0 {
                    return Some(token.start);
                }
            }
            TokenKind::Text if !braced && braces == 0 => {
                let start = at.max(token.start);
                if let Some(offset) = source[start..token.end].find(']') {
                    // LaTeX ends an optional argument at the first unbraced closing bracket.
                    return Some(start + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn without_comments(source: &str, tokens: &[Token<'_>], mut start: usize, end: usize) -> String {
    let mut value = String::new();
    for token in &tokens[tokens.partition_point(|token| token.end <= start)..] {
        if token.start >= end {
            break;
        }
        if token.kind == TokenKind::Comment {
            value.push_str(&source[start..token.start]);
            // A comment also consumes the end of its line.
            start = end.min(token.end.saturating_add(1));
        }
    }
    value.push_str(&source[start..end]);
    value
}
