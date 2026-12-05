//! Safe project archiving: export source zips and import Overleaf/standard zips without
//! ever writing outside the chosen folder.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use tempfile::NamedTempFile;
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::is_ignored;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::adapters::atomic::write_atomic;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::tree::path_of;

/// Hard cap on total uncompressed bytes extracted from an imported archive (200 MiB).
const MAX_IMPORT_BYTES: u64 = 200 * 1024 * 1024;
const UNIX_SYMLINK_MASK: u32 = 0o170000;
const UNIX_SYMLINK_MODE: u32 = 0o120000;

/// Writes `bytes` (e.g. a compiled PDF) atomically to `destination`.
pub fn export_bytes(destination: &Path, bytes: &[u8]) -> AppResult<()> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    write_atomic(destination, bytes)?;
    Ok(())
}

/// Archives the project at `root` into `destination`, skipping `.git`, `.tinteiro`, hidden
/// files, and symlinks that escape `root`.
pub fn export_zip(root: &Path, destination: &Path) -> AppResult<()> {
    let root = dunce::canonicalize(root)?;
    let parent = destination.parent().ok_or_else(|| {
        AppError::new(
            ErrorCode::InvalidPath,
            "destination zip path has no parent folder",
        )
    })?;
    fs::create_dir_all(parent)?;
    let temp = NamedTempFile::new_in(parent)?;
    let mut writer = ZipWriter::new(temp);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    write_dir_to_zip(&root, &root, None, &mut writer, options)?;
    let temp = writer.finish().map_err(zip_error)?;
    temp.persist(destination).map_err(|failure| failure.error)?;
    Ok(())
}

fn write_dir_to_zip<W: Write + std::io::Seek>(
    root: &Path,
    dir: &Path,
    prefix: Option<&RelPath>,
    writer: &mut ZipWriter<W>,
    options: SimpleFileOptions,
) -> AppResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(rel) = prefix.map_or_else(|| RelPath::new(&name), |parent| parent.join(&name))
        else {
            continue;
        };
        if is_ignored(&rel) {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_symlink() {
            let Ok(canonical) = dunce::canonicalize(&path) else {
                continue;
            };
            if !canonical.starts_with(root) || canonical.is_dir() {
                continue;
            }
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            write_dir_to_zip(root, &path, Some(&rel), writer, options)?;
        } else if metadata.is_file() {
            writer
                .start_file(rel.as_str(), options)
                .map_err(zip_error)?;
            writer.write_all(&fs::read(&path)?)?;
        }
    }
    Ok(())
}

/// Extracts `zip_path` into a new or empty `destination` folder. Rejects symlinks, entries
/// escaping `destination` (Zip Slip), and archives exceeding `MAX_IMPORT_BYTES`.
pub fn import_zip(zip_path: &Path, destination: &Path) -> AppResult<()> {
    if destination.exists() {
        if !destination.is_dir() {
            return Err(AppError::new(
                ErrorCode::AlreadyExists,
                format!("`{}` is not a folder", destination.display()),
            ));
        }
        if fs::read_dir(destination)?.next().is_some() {
            return Err(AppError::new(
                ErrorCode::AlreadyExists,
                format!("`{}` is not empty", destination.display()),
            ));
        }
    }

    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(file).map_err(zip_error)?;

    // Validate all entries before creating or writing anything.
    let mut total_bytes: u64 = 0;
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(zip_error)?;
        if entry.is_dir() {
            continue;
        }
        let raw_name = entry.name();
        if raw_name.starts_with("__MACOSX/") {
            continue;
        }
        if entry
            .unix_mode()
            .is_some_and(|mode| (mode & UNIX_SYMLINK_MASK) == UNIX_SYMLINK_MODE)
        {
            return Err(AppError::new(
                ErrorCode::OutsideProject,
                format!("symbolic link `{raw_name}` is not allowed in imported archives"),
            ));
        }
        let _rel = RelPath::new(raw_name)?;
        total_bytes = total_bytes.saturating_add(entry.size());
        if total_bytes > MAX_IMPORT_BYTES {
            return Err(AppError::new(
                ErrorCode::Io,
                "archive exceeds the maximum supported uncompressed size",
            ));
        }
    }

    fs::create_dir_all(destination)?;
    let mut written_total: u64 = 0;
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(zip_error)?;
        if entry.is_dir() {
            continue;
        }
        let raw_name = entry.name().to_owned();
        if raw_name.starts_with("__MACOSX/") {
            continue;
        }
        let rel = RelPath::new(&raw_name)?;
        if is_ignored(&rel) {
            continue;
        }
        let remaining = MAX_IMPORT_BYTES.saturating_sub(written_total);
        let mut buf = Vec::new();
        entry.take(remaining + 1).read_to_end(&mut buf)?;
        written_total = written_total.saturating_add(buf.len() as u64);
        if written_total > MAX_IMPORT_BYTES {
            return Err(AppError::new(
                ErrorCode::Io,
                "archive exceeds the maximum supported uncompressed size",
            ));
        }
        let target = path_of(destination, &rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        write_atomic(&target, &buf)?;
    }
    Ok(())
}

fn zip_error(error: zip::result::ZipError) -> AppError {
    AppError::new(ErrorCode::Io, error.to_string())
}
