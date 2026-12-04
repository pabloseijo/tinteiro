//! Preview, apply and undo replacements in the saved text of an open project.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::LazyLock;

use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::{FileKind, classify};
use tinteiro_core::text::{LineEnding, to_lf};
use ts_rs::TS;

use crate::adapters::atomic::write_atomic_checked;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::Revision;
use crate::session::{Session, lock};
use crate::tree;

const DISPLAY_LIMIT: usize = 200;
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\w").unwrap());

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct SearchQuery {
    pub query: String,
    pub replacement: Option<String>,
    pub regex: bool,
    pub case_sensitive: bool,
    pub whole_word: bool,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct SearchMatch {
    pub file: RelPath,
    pub line: u32,
    pub context: String,
    pub before: String,
    pub after: Option<String>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct SearchPreview {
    pub id: u32,
    pub matches: Vec<SearchMatch>,
    pub total: u32,
    pub files: u32,
    pub changes: u32,
}

struct Edit {
    file: RelPath,
    path: PathBuf,
    before: String,
    after: String,
}

impl Edit {
    fn reverse(&mut self) {
        std::mem::swap(&mut self.before, &mut self.after);
    }
}

#[derive(Default)]
pub struct ProjectSearch {
    generation: u32,
    preview: Vec<Edit>,
    undo: Vec<Edit>,
}

impl ProjectSearch {
    pub fn preview(&mut self, session: &Session, query: &SearchQuery) -> AppResult<SearchPreview> {
        self.generation = self.generation.wrapping_add(1);
        self.preview.clear();
        let mut result = SearchPreview {
            id: self.generation,
            matches: Vec::new(),
            total: 0,
            files: 0,
            changes: 0,
        };
        if query.query.is_empty() {
            return Ok(result);
        }
        let pattern = if query.regex {
            query.query.clone()
        } else {
            regex::escape(&query.query)
        };
        let regex = RegexBuilder::new(&pattern)
            .case_insensitive(!query.case_sensitive)
            .multi_line(true)
            .crlf(true)
            .build()
            .map_err(|error| search_error("projectSearch.invalidRegex", error.to_string()))?;
        let mut edits = Vec::new();
        for file in tree::files(&tree::list(&session.root)?) {
            if matches!(classify(&file), FileKind::Image | FileKind::Pdf) {
                continue;
            }
            let entry = tree::path_of(&session.root, &file);
            let metadata = match fs::symlink_metadata(&entry) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            if !metadata.file_type().is_file() || metadata.permissions().readonly() {
                continue;
            }
            let path = session.resolve_existing(&file)?;
            let Ok(before) = String::from_utf8(fs::read(&path)?) else {
                continue;
            };
            if before
                .bytes()
                .any(|byte| byte.is_ascii_control() && !matches!(byte, b'\n' | b'\r' | b'\t' | 12))
            {
                continue;
            }
            let total = result.total;
            let after = scan(&regex, query, &file, &before, &mut result);
            if result.total > total {
                result.files += 1;
            }
            if let Some(after) = after {
                edits.push(Edit {
                    file,
                    path,
                    before,
                    after,
                });
            }
        }
        self.preview = edits;
        Ok(result)
    }

    /// Commits the selected preview, or reverses the last successful batch.
    pub fn apply(
        &mut self,
        session: &Session,
        preview: Option<u32>,
        protected: &[RelPath],
    ) -> AppResult<Vec<RelPath>> {
        let edits = match preview {
            Some(id) if id == self.generation => &mut self.preview,
            Some(_) => return Err(search_error("projectSearch.stale", "Preview expired")),
            None => &mut self.undo,
        };
        let restored = preview.is_none();
        let _guard = lock(&session.write_lock);
        for edit in edits.iter() {
            if protected.contains(&edit.file) {
                return Err(search_error("projectSearch.unsaved", edit.file.to_string()));
            }
            if !current(session, edit, &edit.before) {
                return Err(search_error("projectSearch.stale", edit.file.to_string()));
            }
        }
        for (index, edit) in edits.iter().enumerate() {
            if let Err(mut error) = write(session, edit, &edit.before, &edit.after) {
                let mut failed = Vec::new();
                for written in edits[..index].iter().rev() {
                    if write(session, written, &written.after, &written.before).is_err() {
                        failed.push(written.file.clone());
                    }
                }
                if !failed.is_empty() {
                    error.message_key = "projectSearch.partial".into();
                    error.detail = failed
                        .iter()
                        .map(RelPath::as_str)
                        .collect::<Vec<_>>()
                        .join(", ");
                    // Retain the snapshot for anything still applied, even after an I/O failure.
                    if restored {
                        edits.retain(|edit| !failed.contains(&edit.file));
                    } else {
                        let mut remaining = std::mem::take(edits);
                        remaining.retain(|edit| failed.contains(&edit.file));
                        for edit in &mut remaining {
                            edit.reverse();
                        }
                        self.undo = remaining;
                    }
                }
                return Err(error);
            }
        }
        let files = edits
            .iter()
            .map(|edit| edit.file.clone())
            .collect::<Vec<_>>();
        if !files.is_empty() {
            let mut committed = std::mem::take(edits);
            if !restored {
                for edit in &mut committed {
                    edit.reverse();
                }
                self.undo = committed;
            }
            self.preview.clear();
        }
        Ok(files)
    }
}

fn word(ch: char) -> bool {
    WORD.is_match(ch.encode_utf8(&mut [0; 4]))
}

fn clip(text: &str, limit: usize) -> String {
    let mut chars = text.chars();
    let mut shortened: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        shortened.push('…');
    }
    shortened
}

fn scan(
    regex: &Regex,
    query: &SearchQuery,
    file: &RelPath,
    text: &str,
    result: &mut SearchPreview,
) -> Option<String> {
    let mut after = query.replacement.as_ref().map(|_| String::new());
    let ending = LineEnding::detect(text);
    let mut cursor = 0;
    let mut last_match = 0;
    let mut line = 1u32;
    for captures in regex.captures_iter(text) {
        let matched = captures.get(0).expect("group zero always exists");
        let (start, end) = (matched.start(), matched.end());
        if query.whole_word
            && (text[..start].chars().next_back().is_some_and(word)
                || text[end..].chars().next().is_some_and(word))
        {
            continue;
        }
        result.total += 1;
        let replacement = query.replacement.as_ref().map(|template| {
            let mut value = String::new();
            if query.regex {
                captures.expand(template, &mut value);
            } else {
                value.push_str(template);
            }
            ending.apply(&to_lf(&value))
        });
        if let (Some(output), Some(value)) = (&mut after, &replacement) {
            output.push_str(&text[cursor..start]);
            output.push_str(value);
            cursor = end;
            if value != matched.as_str() {
                result.changes += 1;
            }
        }
        if result.matches.len() < DISPLAY_LIMIT {
            line += text[last_match..start]
                .bytes()
                .filter(|byte| *byte == b'\n')
                .count() as u32;
            last_match = start;
            let left: String = text[..start]
                .chars()
                .rev()
                .take_while(|ch| *ch != '\n')
                .take(50)
                .collect();
            let context: String = left
                .chars()
                .rev()
                .chain(text[start..].chars().take_while(|ch| *ch != '\n').take(90))
                .collect();
            result.matches.push(SearchMatch {
                file: file.clone(),
                line,
                context: context.trim_end_matches('\r').into(),
                before: clip(matched.as_str(), 120),
                after: replacement.as_ref().map(|value| clip(value, 120)),
            });
        }
    }
    after.and_then(|mut output| {
        output.push_str(&text[cursor..]);
        (output != text).then_some(output)
    })
}

fn search_error(key: &str, detail: impl Into<String>) -> AppError {
    let mut error = AppError::new(ErrorCode::Conflict, detail);
    error.message_key = key.into();
    error
}

fn current(session: &Session, edit: &Edit, expected: &str) -> bool {
    fs::symlink_metadata(tree::path_of(&session.root, &edit.file))
        .is_ok_and(|metadata| metadata.is_file() && !metadata.permissions().readonly())
        && session
            .resolve_existing(&edit.file)
            .is_ok_and(|path| path == edit.path)
        && fs::read(&edit.path).is_ok_and(|bytes| bytes == expected.as_bytes())
}

fn write(session: &Session, edit: &Edit, before: &str, after: &str) -> AppResult<()> {
    let mut stale = false;
    write_atomic_checked(&edit.path, after.as_bytes(), |temp| {
        if !current(session, edit, before) {
            stale = true;
            return Err(io::Error::other("file changed"));
        }
        session.note_own_write(&edit.file, Revision::of(temp));
        Ok(())
    })
    .map_err(|error| {
        if stale {
            search_error("projectSearch.stale", edit.file.to_string())
        } else {
            AppError::new(ErrorCode::Io, format!("{}: {error}", edit.file))
        }
    })?;
    Ok(())
}
