//! Pure anchoring logic for local margin comments stored in `.tinteiro/comments.json`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::paths::RelPath;

pub const COMMENTS_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Comment {
    pub id: String,
    pub rel: RelPath,
    /// 1-based line number.
    pub line: u32,
    pub quote: String,
    pub context_before: String,
    pub context_after: String,
    pub body: String,
    #[serde(default)]
    pub author: Option<String>,
    pub resolved: bool,
    pub detached: bool,
    /// Seconds since the Unix epoch.
    #[ts(type = "number")]
    pub created_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentsFile {
    pub version: u32,
    pub comments: Vec<Comment>,
}

impl Default for CommentsFile {
    fn default() -> Self {
        Self {
            version: COMMENTS_VERSION,
            comments: Vec::new(),
        }
    }
}

/// Captures `(quote, context_before, context_after)` around a 1-based `line` in `text`.
pub fn anchor_for_line(text: &str, line: u32) -> (String, String, String) {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return (String::new(), String::new(), String::new());
    }
    let idx = (line.saturating_sub(1) as usize).min(lines.len() - 1);
    let quote = lines[idx].trim().to_owned();
    let before = idx
        .checked_sub(1)
        .map(|i| lines[i].trim().to_owned())
        .unwrap_or_default();
    let after = lines
        .get(idx + 1)
        .map(|s| s.trim().to_owned())
        .unwrap_or_default();
    (quote, before, after)
}

/// Re-anchors comments belonging to `rel` against the current `text`.
pub fn relocate_comments(comments: &mut [Comment], rel: &RelPath, text: &str) {
    let lines: Vec<&str> = text.lines().collect();
    for comment in comments.iter_mut().filter(|c| &c.rel == rel) {
        if lines.is_empty() {
            comment.detached = true;
            continue;
        }
        if comment.quote.is_empty() {
            comment.line = comment.line.clamp(1, lines.len() as u32);
            comment.detached = false;
            continue;
        }
        let current_idx = comment.line.saturating_sub(1) as usize;
        let mut best: Option<(i32, usize, usize)> = None; // (context_score, distance, 0-based idx)
        for (idx, line) in lines.iter().enumerate() {
            if !line.contains(&comment.quote) {
                continue;
            }
            let mut score = 0;
            if !comment.context_before.is_empty()
                && idx
                    .checked_sub(1)
                    .and_then(|i| lines.get(i))
                    .is_some_and(|l| l.contains(&comment.context_before))
            {
                score += 1;
            }
            if !comment.context_after.is_empty()
                && lines
                    .get(idx + 1)
                    .is_some_and(|l| l.contains(&comment.context_after))
            {
                score += 1;
            }
            let dist = idx.abs_diff(current_idx);
            let better = match best {
                None => true,
                Some((best_score, best_dist, _)) => {
                    score > best_score || (score == best_score && dist < best_dist)
                }
            };
            if better {
                best = Some((score, dist, idx));
            }
        }

        if let Some((_, _, idx)) = best {
            comment.line = idx as u32 + 1;
            comment.detached = false;
        } else {
            comment.detached = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel(path: &str) -> RelPath {
        RelPath::new(path).unwrap()
    }

    #[test]
    fn reanchors_across_line_shifts_disambiguates_and_marks_deleted_detached() {
        let original = "intro\nalpha\ncommon line\nbeta\ngamma\ncommon line\ndelta\n";
        let (quote, before, after) = anchor_for_line(original, 6);
        let mut comments = vec![
            Comment {
                id: "1".into(),
                rel: rel("main.tex"),
                line: 6,
                quote,
                context_before: before,
                context_after: after,
                body: "Check this second occurrence".into(),
                author: None,
                resolved: false,
                detached: false,
                created_at: 0,
            },
            Comment {
                id: "2".into(),
                rel: rel("main.tex"),
                line: 2,
                quote: "alpha".into(),
                context_before: "intro".into(),
                context_after: "common line".into(),
                body: "Will be deleted".into(),
                author: None,
                resolved: false,
                detached: false,
                created_at: 0,
            },
        ];

        // Insert 4 lines at the top and delete "alpha".
        let edited = "n1\nn2\nn3\nn4\nintro\ncommon line\nbeta\ngamma\ncommon line\ndelta\n";
        relocate_comments(&mut comments, &rel("main.tex"), edited);

        assert_eq!(comments[0].line, 9);
        assert!(!comments[0].detached);
        assert!(comments[1].detached);
    }
}
