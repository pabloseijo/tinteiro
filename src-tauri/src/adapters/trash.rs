//! Moves entries to the operating system's recycle bin instead of deleting them.

use std::io;
use std::path::Path;

pub fn move_to_trash(path: &Path) -> io::Result<()> {
    trash::delete(path).map_err(|error| io::Error::other(error.to_string()))
}
