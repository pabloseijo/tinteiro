//! Recursive folder watching with debouncing. It reports raw paths; deciding what a path
//! means is the caller's job.

use std::path::{Path, PathBuf};
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, Debouncer, new_debouncer};

pub const DEBOUNCE: Duration = Duration::from_millis(150);

/// Watching stops when this value is dropped.
pub struct Watcher {
    _debouncer: Debouncer<RecommendedWatcher>,
}

pub fn watch(
    root: &Path,
    on_paths: impl Fn(Vec<PathBuf>) + Send + 'static,
) -> notify::Result<Watcher> {
    let mut debouncer = new_debouncer(DEBOUNCE, move |result: DebounceEventResult| {
        // An error or a rescan request means events may have been missed. The tree and the
        // open buffers go stale until the next event, but every write still checks its
        // revision, so no edit can overwrite a change it did not see.
        if let Ok(DebouncedEventBatch::Events(events)) = result {
            on_paths(events.into_iter().map(|event| event.path).collect());
        }
    })?;
    debouncer.watcher().watch(root, RecursiveMode::Recursive)?;
    Ok(Watcher {
        _debouncer: debouncer,
    })
}
