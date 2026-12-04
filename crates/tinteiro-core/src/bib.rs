//! Bibliography metadata for the project index.
use biblatex::{Bibliography, ChunksExt, Entry};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct BibEntry {
    pub key: String,
    pub author: String,
    pub year: String,
    pub title: String,
}

fn summary(entry: &Entry) -> BibEntry {
    let field = |key| {
        entry
            .get(key)
            .map(|chunks| {
                chunks
                    .format_verbatim()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default()
    };
    let year = field("year");
    let year = if year.is_empty() {
        field("date")
            .split('-')
            .next()
            .unwrap_or_default()
            .to_owned()
    } else {
        year
    };
    BibEntry {
        key: entry.key.clone(),
        author: field("author"),
        year,
        title: field("title"),
    }
}

pub fn parse(source: &str) -> Vec<BibEntry> {
    if let Ok(bibliography) = Bibliography::parse(source) {
        return bibliography.iter().map(summary).collect();
    }

    // While editing a broken bibliography, recover at the next entry that starts a line.
    let mut at = 0;
    let starts = source
        .split_inclusive('\n')
        .filter_map(|line| {
            let trimmed = line.trim_start();
            let start = at + line.len() - trimmed.len();
            at += line.len();
            let (kind, _) = trimmed.strip_prefix('@')?.split_once(['{', '('])?;
            let kind = kind.trim();
            (!kind.is_empty() && kind.bytes().all(|byte| byte.is_ascii_alphabetic()))
                .then_some((start, kind))
        })
        .collect::<Vec<_>>();
    let parts = starts.iter().enumerate().map(|(index, (start, kind))| {
        let end = starts.get(index + 1).map_or(source.len(), |(end, _)| *end);
        (*kind, &source[*start..end])
    });
    let mut abbreviations = String::new();
    let mut entries = Vec::new();
    for (kind, part) in parts {
        if kind.eq_ignore_ascii_case("comment") || kind.eq_ignore_ascii_case("preamble") {
            continue;
        }
        let mut candidate = abbreviations.clone();
        candidate.push_str(part);
        if let Ok(bibliography) = Bibliography::parse(&candidate) {
            if kind.eq_ignore_ascii_case("string") {
                abbreviations = candidate;
            } else {
                entries.extend(bibliography.iter().map(summary));
            }
        }
    }
    entries
}
