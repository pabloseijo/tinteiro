//! Pure logic of Tinteiro. Nothing in this crate touches the disk, starts a process or
//! depends on the user interface, so every module can be tested with plain data.

pub mod bib;
pub mod collab;
pub mod comments;
pub mod diagnostics;
pub mod folding;
pub mod history;
pub mod index;
pub mod info;
pub mod paths;
pub mod preamble;
pub mod project;
pub mod scan;
pub mod spelling;
pub mod synctex;
pub mod text;
pub mod visual;
