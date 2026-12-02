//! Reading the project folder into the entries the interface shows.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tinteiro_core::paths::RelPath;
use tinteiro_core::project::{FileKind, classify};

use crate::model::TreeEntry;

pub fn path_of(root: &Path, rel: &RelPath) -> PathBuf {
    let mut path = root.to_path_buf();
    path.extend(rel.components());
    path
}

pub fn list(root: &Path) -> io::Result<Vec<TreeEntry>> {
    walk(root, None)
}

/// The entry for one path, with its subtree when it is a folder.
pub fn entry_at(root: &Path, rel: &RelPath) -> io::Result<TreeEntry> {
    let path = path_of(root, rel);
    let is_dir = fs::metadata(&path)?.is_dir();
    Ok(TreeEntry {
        path: rel.clone(),
        name: rel.file_name().to_owned(),
        is_dir,
        kind: if is_dir {
            FileKind::Other
        } else {
            classify(rel)
        },
        children: if is_dir {
            walk(&path, Some(rel))?
        } else {
            Vec::new()
        },
    })
}

pub fn files(entries: &[TreeEntry]) -> Vec<RelPath> {
    let mut found = Vec::new();
    for entry in entries {
        if entry.is_dir {
            found.extend(files(&entry.children));
        } else {
            found.push(entry.path.clone());
        }
    }
    found
}

fn walk(dir: &Path, rel: Option<&RelPath>) -> io::Result<Vec<TreeEntry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let name = item.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(child_rel) = rel.map_or_else(|| RelPath::new(&name), |parent| parent.join(&name))
        else {
            continue;
        };
        // Following the target would let a link back to an ancestor make the walk endless, so
        // folder links are left out; links to files are listed like any file.
        let Ok(metadata) = fs::metadata(item.path()) else {
            continue;
        };
        let is_dir = metadata.is_dir();
        if is_dir && item.file_type()?.is_symlink() {
            continue;
        }
        entries.push(TreeEntry {
            kind: if is_dir {
                FileKind::Other
            } else {
                classify(&child_rel)
            },
            children: if is_dir {
                walk(&item.path(), Some(&child_rel))?
            } else {
                Vec::new()
            },
            is_dir,
            name,
            path: child_rel,
        });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}
