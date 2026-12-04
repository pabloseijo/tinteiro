//! A per-session cache of parsed sources. Editor drafts are used without writing them to disk.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;

use serde::Deserialize;
use tinteiro_core::bib::{self, BibEntry};
use tinteiro_core::index::{FileIndex, ProjectIndex};
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::is_ignored;
use tinteiro_core::text::to_lf;
use ts_rs::TS;

use crate::error::AppResult;
use crate::model::Revision;
use crate::session::Session;

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct IndexDraft {
    file: RelPath,
    text: String,
}

#[derive(PartialEq, Eq)]
enum IndexedRevision {
    Disk(Revision),
    Draft(String),
}

enum ParsedSource {
    Tex(FileIndex),
    Bib(Vec<BibEntry>),
}

impl ParsedSource {
    fn parse(file: &RelPath, text: &str) -> Self {
        if file
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("bib"))
        {
            Self::Bib(bib::parse(text))
        } else {
            Self::Tex(FileIndex::parse(text))
        }
    }
}

#[derive(Default)]
pub struct IndexService {
    cached: BTreeMap<RelPath, (IndexedRevision, ParsedSource)>,
}

impl IndexService {
    pub fn clear(&mut self) {
        self.cached.clear();
    }

    pub fn invalidate(&mut self, file: &RelPath) {
        self.cached.remove(file);
    }

    pub fn get(
        &mut self,
        session: &Session,
        files: Vec<RelPath>,
        drafts: Vec<IndexDraft>,
    ) -> ProjectIndex {
        let sources: BTreeSet<_> = files
            .into_iter()
            .filter(|file| {
                !is_ignored(file)
                    && file.extension().is_some_and(|ext| {
                        ["tex", "ltx", "bib"]
                            .iter()
                            .any(|kind| ext.eq_ignore_ascii_case(kind))
                    })
            })
            .collect();
        self.cached.retain(|file, _| sources.contains(file));
        let mut drafts: HashMap<_, _> = drafts
            .into_iter()
            .map(|draft| (draft.file, draft.text))
            .collect();
        for file in &sources {
            let previous = self.cached.get(file);
            if let Some(text) = drafts.remove(file) {
                if matches!(previous, Some((IndexedRevision::Draft(last), _)) if last == &text) {
                    continue;
                }
                let index = ParsedSource::parse(file, &text);
                self.cached
                    .insert(file.clone(), (IndexedRevision::Draft(text), index));
            } else {
                match disk_update(session, file, previous) {
                    Ok(Some(entry)) => {
                        self.cached.insert(file.clone(), entry);
                    }
                    Ok(None) => {}
                    Err(_) => {
                        self.cached.remove(file);
                    }
                }
            }
        }
        let mut files = BTreeMap::new();
        let mut bibliography = Vec::new();
        for (path, (_, index)) in &self.cached {
            match index {
                ParsedSource::Tex(index) => {
                    files.insert(path, index);
                }
                ParsedSource::Bib(entries) => bibliography.extend_from_slice(entries),
            }
        }
        ProjectIndex {
            bibliography,
            ..ProjectIndex::build(session.main_file().as_ref(), &files)
        }
    }
}

fn disk_update(
    session: &Session,
    file: &RelPath,
    existing: Option<&(IndexedRevision, ParsedSource)>,
) -> AppResult<Option<(IndexedRevision, ParsedSource)>> {
    let path = session.resolve_existing(file)?;
    let revision = IndexedRevision::Disk(Revision::of(&fs::metadata(&path)?));
    if existing.is_some_and(|(previous, _)| previous == &revision) {
        return Ok(None);
    }
    let bytes = fs::read(path)?;
    let index = ParsedSource::parse(file, &to_lf(&String::from_utf8_lossy(&bytes)));
    Ok(Some((revision, index)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_overrides_only_its_file_and_is_discarded_when_closed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(dir.path()).unwrap();
        let main = RelPath::new("main.tex").unwrap();
        let chapter = RelPath::new("chapter.tex").unwrap();
        fs::write(
            root.join(main.as_str()),
            "\\section{Start}\n\\input{chapter}",
        )
        .unwrap();
        fs::write(root.join(chapter.as_str()), "\\section{Saved}").unwrap();
        let session = Session::new("project".into(), root.clone(), Some(main.clone()));
        let mut service = IndexService::default();
        let files = vec![main.clone(), chapter.clone()];

        assert_eq!(
            service.get(&session, files.clone(), vec![]).outline[1].title,
            "Saved"
        );
        let draft = IndexDraft {
            file: chapter.clone(),
            text: "\\section{Edited}".into(),
        };
        assert_eq!(
            service.get(&session, files.clone(), vec![draft]).outline[1].title,
            "Edited"
        );
        assert!(
            disk_update(&session, &main, service.cached.get(&main))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            fs::read_to_string(root.join(chapter.as_str())).unwrap(),
            "\\section{Saved}"
        );

        assert_eq!(
            service.get(&session, files.clone(), vec![]).outline[1].title,
            "Saved"
        );
        fs::write(root.join(chapter.as_str()), "\\section{Edited externally}").unwrap();
        assert_eq!(
            service.get(&session, files.clone(), vec![]).outline[1].title,
            "Edited externally"
        );
        fs::remove_file(root.join(chapter.as_str())).unwrap();
        assert_eq!(service.get(&session, files, vec![]).outline.len(), 1);
    }

    #[test]
    fn a_watcher_notification_invalidates_a_file_with_the_same_revision() {
        let dir = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(dir.path()).unwrap();
        let main = RelPath::new("main.tex").unwrap();
        let path = root.join(main.as_str());
        fs::write(&path, "\\section{Before}").unwrap();
        let metadata = fs::metadata(&path).unwrap();
        let session = Session::new("project".into(), root, Some(main.clone()));
        let mut service = IndexService::default();
        let files = vec![main.clone()];
        assert_eq!(
            service.get(&session, files.clone(), vec![]).outline[0].title,
            "Before"
        );

        fs::write(&path, "\\section{Change}").unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(metadata.modified().unwrap())
            .unwrap();
        assert_eq!(
            Revision::of(&metadata),
            Revision::of(&fs::metadata(&path).unwrap())
        );
        service.invalidate(&main);

        assert_eq!(
            service.get(&session, files, vec![]).outline[0].title,
            "Change"
        );
    }
}
