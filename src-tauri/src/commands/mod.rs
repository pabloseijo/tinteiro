//! Tauri commands. Each one deserialises its arguments, calls one service method and returns;
//! behaviour lives in the services.

pub mod app;
pub mod comments;
pub mod compile;
pub mod editor;
pub mod files;
pub mod history;
pub mod identity;
pub mod journal;
pub mod library;
pub mod projects;
pub mod share;
pub mod vault;
