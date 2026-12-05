//! Local project comments stored in `<project>/.tinteiro/comments.json`, never in `.tex` files.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tinteiro_core::comments::{
    COMMENTS_VERSION, Comment, CommentsFile, anchor_for_line, relocate_comments,
};
use tinteiro_core::paths::RelPath;

use super::now_seconds;
use crate::adapters::atomic::write_atomic;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::session::{Sessions, lock};

pub struct CommentService {
    sessions: Arc<Sessions>,
}

impl CommentService {
    pub fn new(sessions: Arc<Sessions>) -> Self {
        Self { sessions }
    }

    pub fn list(&self, project: &str) -> AppResult<Vec<Comment>> {
        let session = self.sessions.get(project)?;
        let mut stored = read_comments(&session.root)?;
        let rels: HashSet<RelPath> = stored.comments.iter().map(|c| c.rel.clone()).collect();
        for rel in rels {
            if let Ok(resolved) = session.resolve_existing(&rel)
                && let Ok(text) = fs::read_to_string(resolved)
            {
                relocate_comments(&mut stored.comments, &rel, &text);
            } else {
                for comment in stored.comments.iter_mut().filter(|c| c.rel == rel) {
                    comment.detached = true;
                }
            }
        }
        stored
            .comments
            .sort_by(|a, b| a.rel.cmp(&b.rel).then_with(|| a.line.cmp(&b.line)));
        Ok(stored.comments)
    }

    pub fn add(
        &self,
        project: &str,
        rel: &RelPath,
        line: u32,
        body: &str,
        author: Option<String>,
    ) -> AppResult<Comment> {
        let trimmed = body.trim();
        if trimmed.is_empty() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "comment body cannot be empty",
            ));
        }
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let file_path = session.resolve_existing(rel)?;
        let text = fs::read_to_string(&file_path)?;
        let (quote, context_before, context_after) = anchor_for_line(&text, line);

        let mut stored = read_comments(&session.root)?;
        let now = now_seconds();
        let nonce = &tinteiro_core::collab::random_token()[..8];
        let comment = Comment {
            id: format!("c-{now}-{nonce}-{}", stored.comments.len() + 1),
            rel: rel.clone(),
            line,
            quote,
            context_before,
            context_after,
            body: trimmed.to_owned(),
            author: author.and_then(|a| {
                let t = a.trim();
                (!t.is_empty()).then(|| t.to_owned())
            }),
            resolved: false,
            detached: false,
            created_at: now,
        };
        stored.version = COMMENTS_VERSION;
        stored.comments.push(comment.clone());
        write_comments(&session.root, &stored)?;
        Ok(comment)
    }

    pub fn toggle_resolved(&self, project: &str, comment_id: &str) -> AppResult<()> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let mut stored = read_comments(&session.root)?;
        let comment = stored
            .comments
            .iter_mut()
            .find(|c| c.id == comment_id)
            .ok_or_else(|| {
                AppError::new(
                    ErrorCode::NotFound,
                    format!("unknown comment `{comment_id}`"),
                )
            })?;
        comment.resolved = !comment.resolved;
        write_comments(&session.root, &stored)
    }

    pub fn delete(&self, project: &str, comment_id: &str) -> AppResult<()> {
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let mut stored = read_comments(&session.root)?;
        let before = stored.comments.len();
        stored.comments.retain(|c| c.id != comment_id);
        if stored.comments.len() == before {
            return Err(AppError::new(
                ErrorCode::NotFound,
                format!("unknown comment `{comment_id}`"),
            ));
        }
        write_comments(&session.root, &stored)
    }
}

fn comments_path(root: &Path) -> PathBuf {
    root.join(".tinteiro").join("comments.json")
}

fn read_comments(root: &Path) -> AppResult<CommentsFile> {
    let path = comments_path(root);
    match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| AppError::new(ErrorCode::Io, error.to_string())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(CommentsFile::default()),
        Err(error) => Err(error.into()),
    }
}

fn write_comments(root: &Path, stored: &CommentsFile) -> AppResult<()> {
    let path = comments_path(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec_pretty(stored).map_err(std::io::Error::other)?;
    write_atomic(&path, &bytes)?;
    Ok(())
}
