//! The error type that crosses the IPC boundary. `code` is stable and meant for logic,
//! `message_key` is an i18n key, and `detail` is technical text for the log panel.

use std::io;

use serde::Serialize;
use thiserror::Error;
use tinteiro_core::paths::PathError;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "ErrorCode.ts")]
pub enum ErrorCode {
    /// The file changed on disk after the revision the caller holds.
    Conflict,
    NotFound,
    AlreadyExists,
    /// A path that is absolute, leaves the project, or resolves outside it through a link.
    OutsideProject,
    InvalidPath,
    /// The file is not valid UTF-8, so writing it back could corrupt it.
    ReadOnly,
    UnknownProject,
    /// No TeX engine was found on this machine.
    EngineMissing,
    /// The project has no main file to compile.
    NoMainFile,
    Io,
}

impl ErrorCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Conflict => "conflict",
            Self::NotFound => "not_found",
            Self::AlreadyExists => "already_exists",
            Self::OutsideProject => "outside_project",
            Self::InvalidPath => "invalid_path",
            Self::ReadOnly => "read_only",
            Self::UnknownProject => "unknown_project",
            Self::EngineMissing => "engine_missing",
            Self::NoMainFile => "no_main_file",
            Self::Io => "io",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS, Error)]
#[error("{code:?}: {detail}")]
#[ts(export, export_to = "AppError.ts")]
pub struct AppError {
    pub code: ErrorCode,
    pub message_key: String,
    pub detail: String,
}

impl AppError {
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            message_key: format!("error.{}", code.as_str()),
            detail: detail.into(),
        }
    }
}

impl From<PathError> for AppError {
    fn from(error: PathError) -> Self {
        let code = match error {
            PathError::Absolute | PathError::EscapesRoot => ErrorCode::OutsideProject,
            PathError::Empty | PathError::InvalidComponent(_) => ErrorCode::InvalidPath,
        };
        Self::new(code, error.to_string())
    }
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        let code = match error.kind() {
            io::ErrorKind::NotFound => ErrorCode::NotFound,
            io::ErrorKind::AlreadyExists => ErrorCode::AlreadyExists,
            _ => ErrorCode::Io,
        };
        Self::new(code, error.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
