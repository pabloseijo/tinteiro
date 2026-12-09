//! Atomic file replacement: the new content is written and synced to a temporary file in the
//! same directory, then renamed over the target in one step. A crash or an error at any point
//! leaves either the old file or the new one, never a mix.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use tempfile::NamedTempFile;

pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<fs::Metadata> {
    write_atomic_checked(path, bytes, |_| Ok(()))
}

/// Publishes a complete file only when the destination does not already exist.
pub fn write_atomic_new(path: &Path, bytes: &[u8]) -> io::Result<fs::Metadata> {
    let temp = write_temp(path, bytes)?;
    let written = temp.as_file().metadata()?;
    temp.persist_noclobber(path)
        .map_err(|failure| failure.error)?;
    Ok(written)
}

/// Like [`write_atomic`], but runs `before_rename` once the temporary file is complete and
/// right before it replaces the target. Returning an error abandons the write. Callers use it
/// to re-check that the target did not change, which narrows the check-then-write window.
///
/// The metadata handed to the closure and returned on success is the temporary file's. A
/// rename keeps size and modification time, so it describes the final file exactly, with no
/// window in which another writer could slip in between the rename and a later stat.
pub fn write_atomic_checked(
    path: &Path,
    bytes: &[u8],
    before_rename: impl FnOnce(&fs::Metadata) -> io::Result<()>,
) -> io::Result<fs::Metadata> {
    let temp = write_temp(path, bytes)?;
    // The temporary file is created private; keep the mode the user's file had.
    if let Ok(existing) = fs::metadata(path) {
        fs::set_permissions(temp.path(), existing.permissions())?;
    }
    let written = temp.as_file().metadata()?;
    before_rename(&written)?;
    temp.persist(path).map_err(|failure| failure.error)?;
    Ok(written)
}

fn write_temp(path: &Path, bytes: &[u8]) -> io::Result<NamedTempFile> {
    let directory = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
    let mut temp = NamedTempFile::new_in(directory)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    Ok(temp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(dir: &Path) -> Vec<String> {
        let mut found: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        found.sort();
        found
    }

    #[test]
    fn replaces_the_content_and_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.tex");
        fs::write(&file, "old").unwrap();
        write_atomic(&file, b"new").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "new");
        assert_eq!(names(dir.path()), ["a.tex"]);
    }

    #[test]
    fn an_abandoned_write_keeps_the_old_file_and_cleans_up() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.tex");
        fs::write(&file, "old").unwrap();
        let result = write_atomic_checked(&file, b"new", |_| {
            Err(io::Error::other("interrupted before the rename"))
        });
        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "old");
        assert_eq!(names(dir.path()), ["a.tex"]);
    }
}
