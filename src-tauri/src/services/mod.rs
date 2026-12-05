pub mod archive;
pub mod comments;
pub mod compile;
pub mod files;
pub mod history;
pub mod identity;
pub mod index;
pub mod journal;
pub mod library;
pub mod projects;
pub mod search;
pub mod share;
pub mod spelling;
pub mod store;
pub mod templates;
pub mod trash;
pub mod vault;

use sha2::{Digest, Sha256};

/// A short, stable name for a path or project, safe to use as a file name.
pub fn short_hash(input: &str) -> String {
    Sha256::digest(input.as_bytes())
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}
