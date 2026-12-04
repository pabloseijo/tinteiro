//! Integration tests for the project and file services, on real temporary folders. Every
//! project lives under a path with spaces and non-ASCII characters on purpose.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use tempfile::TempDir;
use tinteiro_app::error::ErrorCode;
use tinteiro_app::model::{ChangeKind, FsChanged, ProjectSnapshot};
use tinteiro_app::services::projects::EventSink;
use tinteiro_app::services::search::SearchQuery;
use tinteiro_app::services::spelling::SpellLanguage;
use tinteiro_app::state::{AppDirs, AppState};
use tinteiro_core::paths::RelPath;

struct Fixture {
    _sandbox: TempDir,
    app: AppState,
    events: Arc<Mutex<Vec<FsChanged>>>,
    folder: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let sandbox = tempfile::tempdir().unwrap();
        let folder = sandbox.path().join("1º Cuatri").join("Mi proyecto Ñandú");
        fs::create_dir_all(&folder).unwrap();
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink: EventSink = {
            let events = events.clone();
            Arc::new(move |event| events.lock().unwrap().push(event))
        };
        let dirs = AppDirs {
            config: sandbox.path().join("config"),
            data: sandbox.path().join("data"),
            cache: sandbox.path().join("cache"),
            dictionaries: sandbox.path().join("dictionaries"),
        };
        Self {
            app: AppState::new(&dirs, sink, Arc::new(|_| {})),
            _sandbox: sandbox,
            events,
            folder,
        }
    }

    fn put(&self, name: &str, content: impl AsRef<[u8]>) {
        let path = self.folder.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn open(&self) -> ProjectSnapshot {
        self.app
            .projects
            .open(self.folder.to_str().unwrap())
            .unwrap()
    }

    /// Lets the watcher finish reporting what the test set up. macOS replays the creation of
    /// files made just before watching started, so those events are dropped before the test acts.
    fn settle(&self) {
        sleep(Duration::from_millis(1000));
        self.events.lock().unwrap().clear();
    }

    /// Waits for the watcher to settle, then returns every batch it reported.
    fn events_after_settling(&self, expect_at_least: usize) -> Vec<FsChanged> {
        let deadline = Instant::now() + Duration::from_secs(8);
        while self.events.lock().unwrap().len() < expect_at_least && Instant::now() < deadline {
            sleep(Duration::from_millis(50));
        }
        // Long enough for a duplicate batch to show up if the debouncer let one through.
        sleep(Duration::from_millis(900));
        self.events.lock().unwrap().clone()
    }
}

fn rel(path: &str) -> RelPath {
    RelPath::new(path).unwrap()
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_bundled_dictionary_works_until_an_import_replaces_it() {
    let fx = Fixture::new();
    let bundled = fx
        .folder
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("dictionaries");
    fs::create_dir_all(&bundled).unwrap();
    fs::write(bundled.join("es_ES.aff"), "SET UTF-8\n").unwrap();
    fs::write(bundled.join("es_ES.dic"), "1\nhola\n").unwrap();
    assert!(fx.app.spell.installed(SpellLanguage::Es));
    assert!(!fx.app.spell.installed(SpellLanguage::Gl));
    let project = fx.open();
    let check = |text| {
        fx.app
            .spell
            .check(&project.id, SpellLanguage::Es, text)
            .unwrap()
    };
    assert_eq!(check("hola mundo").len(), 1);

    let outside = tempfile::tempdir().unwrap();
    let aff = outside.path().join("mine.aff");
    fs::write(&aff, "SET UTF-8\n").unwrap();
    fs::write(aff.with_extension("dic"), "2\nhola\nmundo\n").unwrap();
    fx.app.spell.import(SpellLanguage::Es, &aff).unwrap();
    assert!(check("hola mundo").is_empty());
}

#[test]
fn spelling_import_and_custom_words_survive_reopening_the_project() {
    let fx = Fixture::new();
    let outside = tempfile::tempdir().unwrap();
    let aff = outside.path().join("english.aff");
    fs::write(&aff, "SET UTF-8\nTRY etaoinshrdlucmfwypvbgkjqxz\n").unwrap();
    fs::write(aff.with_extension("dic"), "2\nhello\nworld\n").unwrap();
    fx.app.spell.import(SpellLanguage::En, &aff).unwrap();
    assert!(fx.app.spell.installed(SpellLanguage::En));
    assert!(!fx.app.spell.installed(SpellLanguage::Gl));
    let project = fx.open();
    let words = "😀 Hello helo \\cite{hhg} $ss$ world";
    let found = fx
        .app
        .spell
        .check(&project.id, SpellLanguage::En, words)
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].from, found[0].to), (9, 13));
    assert!(
        fx.app
            .spell
            .suggest(SpellLanguage::En, "helo")
            .unwrap()
            .contains(&"hello".to_owned())
    );
    fx.put(".tinteiro/dictionary.txt", "existing");
    fx.app.spell.add_word(&project.id, "Helo").unwrap();
    fx.app.spell.add_word(&project.id, "helo").unwrap();
    assert_eq!(
        fs::read_to_string(fx.folder.join(".tinteiro/dictionary.txt")).unwrap(),
        "existing\nhelo\n"
    );
    fx.app.projects.close(&project.id);
    let reopened = fx.open();
    assert!(
        fx.app
            .spell
            .check(&reopened.id, SpellLanguage::En, words)
            .unwrap()
            .is_empty()
    );
    fs::remove_file(aff.with_extension("dic")).unwrap();
    assert!(fx.app.spell.import(SpellLanguage::En, &aff).is_err());
    assert!(
        fx.app
            .spell
            .check(&reopened.id, SpellLanguage::En, words)
            .unwrap()
            .is_empty()
    );
}

#[test]
#[ignore = "needs local Hunspell dictionaries named en_US, es_ES and gl_ES"]
fn imported_english_spanish_and_galician_dictionaries_check_real_words() {
    let fx = Fixture::new();
    let project = fx.open();
    let dir = PathBuf::from(std::env::var_os("TINTEIRO_TEST_DICTIONARIES").unwrap());
    for (language, name, word) in [
        (SpellLanguage::En, "en_US", "language"),
        (SpellLanguage::Es, "es_ES", "corazón"),
        (SpellLanguage::Gl, "gl_ES", "galego"),
    ] {
        fx.app
            .spell
            .import(language, &dir.join(format!("{name}.aff")))
            .unwrap();
        let text = format!(
            "{word} zqxzqxzz \\label{{otherbadword}} \\cite{{thisisanotherkey}} $mathbadword$"
        );
        let found = fx.app.spell.check(&project.id, language, &text).unwrap();
        assert_eq!(found.len(), 1, "{name} {found:?}");
        assert_eq!(found[0].from as usize, word.encode_utf16().count() + 1);
    }
}

fn replacement(query: &str, replacement: &str) -> SearchQuery {
    SearchQuery {
        query: query.into(),
        replacement: Some(replacement.into()),
        regex: true,
        case_sensitive: false,
        whole_word: true,
    }
}

#[test]
fn whole_word_matching_can_choose_a_longer_alternative() {
    let fx = Fixture::new();
    fx.put("main.tex", "cats bobcat cat");
    let project = fx.open();
    let preview = fx
        .app
        .files
        .preview_search(&project.id, &replacement("cat|cats", "dog"))
        .unwrap();
    assert_eq!(preview.total, 2);
    fx.app
        .files
        .apply_search(&project.id, Some(preview.id), &[])
        .unwrap();
    assert_eq!(
        fs::read(fx.folder.join("main.tex")).unwrap(),
        b"dog bobcat dog"
    );
}

#[test]
fn a_regex_capture_preserves_the_original_mixed_line_endings() {
    let fx = Fixture::new();
    let source = b"alpha\r\nbeta\r\ngamma\ndelta\r\n";
    fx.put("main.tex", source);
    let project = fx.open();
    let preview = fx
        .app
        .files
        .preview_search(&project.id, &replacement(r"(gamma\ndelta)", "$1"))
        .unwrap();
    assert_eq!((preview.total, preview.changes), (1, 0));
    assert!(
        fx.app
            .files
            .apply_search(&project.id, Some(preview.id), &[])
            .unwrap()
            .is_empty()
    );
    assert_eq!(fs::read(fx.folder.join("main.tex")).unwrap(), source);
}

#[test]
fn project_search_previews_regex_groups_and_restores_exact_bytes_in_one_undo() {
    let fx = Fixture::new();
    fx.put("main.tex", "Note 12\r\nnotebook 5\nNOTE 34\r\nñnote 45\n");
    fx.put("sections/ñ.tex", "note 9\n");
    fx.put("data.csv", "note 7");
    fx.put("data.dat", b"note 6\x00");
    fx.put("photo.png", "note 6");
    fx.put(".hidden/source.tex", "note 8");
    fx.put("legacy.tex", b"note 3 \xff");
    let project = fx.open();
    let preview = fx
        .app
        .files
        .preview_search(&project.id, &replacement(r"note (\d+)", "Ref $1"))
        .unwrap();
    assert_eq!((preview.total, preview.files, preview.changes), (4, 3, 4));
    assert!(
        preview
            .matches
            .iter()
            .any(|entry| entry.file == rel("main.tex")
                && entry.line == 3
                && entry.after.as_deref() == Some("Ref 34"))
    );
    assert_eq!(
        fs::read(fx.folder.join("sections/ñ.tex")).unwrap(),
        b"note 9\n"
    );
    let updated = fx
        .app
        .files
        .apply_search(&project.id, Some(preview.id), &[])
        .unwrap();
    assert_eq!(updated.len(), 3);
    assert_eq!(
        fs::read(fx.folder.join("main.tex")).unwrap(),
        "Ref 12\r\nnotebook 5\nRef 34\r\nñnote 45\n".as_bytes()
    );
    assert_eq!(fs::read(fx.folder.join("data.dat")).unwrap(), b"note 6\x00");
    assert_eq!(
        fx.app.files.apply_search(&project.id, None, &[]).unwrap(),
        updated
    );
    assert_eq!(
        fs::read(fx.folder.join("main.tex")).unwrap(),
        "Note 12\r\nnotebook 5\nNOTE 34\r\nñnote 45\n".as_bytes()
    );
    assert_eq!(
        fs::read(fx.folder.join("sections/ñ.tex")).unwrap(),
        b"note 9\n"
    );
    assert_eq!(fs::read(fx.folder.join("data.csv")).unwrap(), b"note 7");
}

#[test]
fn project_replacement_and_undo_reject_stale_contents_before_writing_other_files() {
    let fx = Fixture::new();
    fx.put("a.tex", "red");
    fx.put("b.tex", "red");
    let project = fx.open();
    let query = replacement("red", "new");
    let preview = fx.app.files.preview_search(&project.id, &query).unwrap();
    let old = fs::metadata(fx.folder.join("b.tex"))
        .unwrap()
        .modified()
        .unwrap();
    fx.put("b.tex", "tan");
    fs::File::options()
        .write(true)
        .open(fx.folder.join("b.tex"))
        .unwrap()
        .set_modified(old)
        .unwrap();
    let stale = fx
        .app
        .files
        .apply_search(&project.id, Some(preview.id), &[])
        .unwrap_err();
    assert_eq!(stale.message_key, "projectSearch.stale");
    assert_eq!(fs::read(fx.folder.join("a.tex")).unwrap(), b"red");
    let next = fx
        .app
        .files
        .preview_search(&project.id, &replacement("red|tan", "new"))
        .unwrap();
    fx.app
        .files
        .apply_search(&project.id, Some(next.id), &[])
        .unwrap();
    fx.put("b.tex", "own");
    assert_eq!(
        fx.app
            .files
            .apply_search(&project.id, None, &[])
            .unwrap_err()
            .message_key,
        "projectSearch.stale"
    );
    assert_eq!(fs::read(fx.folder.join("a.tex")).unwrap(), b"new");
    assert_eq!(fs::read(fx.folder.join("b.tex")).unwrap(), b"own");
}

#[test]
fn project_search_honours_case_literal_text_and_pending_editor_changes() {
    let fx = Fixture::new();
    fx.put("a.tex", "$x $X $xx");
    let project = fx.open();
    let query = SearchQuery {
        case_sensitive: true,
        regex: false,
        ..replacement("$x", "$1")
    };
    let preview = fx.app.files.preview_search(&project.id, &query).unwrap();
    assert_eq!(preview.total, 1);
    assert_eq!(preview.matches[0].after.as_deref(), Some("$1"));
    let blocked = fx
        .app
        .files
        .apply_search(&project.id, Some(preview.id), &[rel("a.tex")])
        .unwrap_err();
    assert_eq!(blocked.message_key, "projectSearch.unsaved");
    assert_eq!(fs::read(fx.folder.join("a.tex")).unwrap(), b"$x $X $xx");
    fx.app
        .files
        .apply_search(&project.id, Some(preview.id), &[])
        .unwrap();
    assert_eq!(fs::read(fx.folder.join("a.tex")).unwrap(), b"$1 $X $xx");
}

#[cfg(windows)]
#[test]
fn project_search_rolls_back_earlier_writes_after_a_sharing_violation() {
    use std::os::windows::fs::OpenOptionsExt;

    let fx = Fixture::new();
    fx.put("a.tex", "red\r\n");
    fx.put("b.tex", "red\n");
    let project = fx.open();
    let preview = fx
        .app
        .files
        .preview_search(&project.id, &replacement("red", "new"))
        .unwrap();
    let second = fs::File::options()
        .read(true)
        .share_mode(1)
        .open(fx.folder.join("b.tex"))
        .unwrap();
    let failure = fx
        .app
        .files
        .apply_search(&project.id, Some(preview.id), &[])
        .unwrap_err();
    assert_eq!(failure.code, ErrorCode::Io);
    assert!(failure.detail.starts_with("b.tex:"));
    assert_eq!(fs::read(fx.folder.join("a.tex")).unwrap(), b"red\r\n");
    assert_eq!(fs::read(fx.folder.join("b.tex")).unwrap(), b"red\n");
    drop(second);
    assert_eq!(
        fx.app
            .files
            .apply_search(&project.id, Some(preview.id), &[])
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn project_search_caps_display_without_limiting_replacements_and_invalidates_old_previews() {
    let fx = Fixture::new();
    fx.put("a.tex", "red\n".repeat(205));
    let project = fx.open();
    let query = replacement("red", "new");
    let preview = fx.app.files.preview_search(&project.id, &query).unwrap();
    assert_eq!((preview.total, preview.matches.len()), (205, 200));
    let error = fx
        .app
        .files
        .preview_search(&project.id, &replacement("(", "new"))
        .unwrap_err();
    assert_eq!(error.message_key, "projectSearch.invalidRegex");
    assert!(
        fx.app
            .files
            .apply_search(&project.id, Some(preview.id), &[])
            .is_err()
    );
    let valid = fx.app.files.preview_search(&project.id, &query).unwrap();
    fx.app
        .files
        .apply_search(&project.id, Some(valid.id), &[])
        .unwrap();
    assert_eq!(
        fs::read_to_string(fx.folder.join("a.tex")).unwrap(),
        "new\n".repeat(205)
    );
}

#[test]
fn a_write_with_a_stale_revision_is_a_conflict_and_changes_nothing() {
    let fx = Fixture::new();
    fx.put("main.tex", "\\documentclass{article}\nold\n");
    let project = fx.open();
    let read = fx.app.files.read(&project.id, &rel("main.tex")).unwrap();

    // Someone else saves the file after we read it.
    sleep(Duration::from_millis(20));
    fx.put("main.tex", "changed elsewhere, and longer");

    let error = fx
        .app
        .files
        .write(&project.id, &rel("main.tex"), "my edit", &read.revision)
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(
        fs::read_to_string(fx.folder.join("main.tex")).unwrap(),
        "changed elsewhere, and longer"
    );
}

#[test]
fn a_write_with_the_current_revision_succeeds_and_returns_the_new_one() {
    let fx = Fixture::new();
    fx.put("main.tex", "one");
    let project = fx.open();
    let first = fx.app.files.read(&project.id, &rel("main.tex")).unwrap();

    let revision = fx
        .app
        .files
        .write(&project.id, &rel("main.tex"), "two", &first.revision)
        .unwrap();
    assert_eq!(
        fs::read_to_string(fx.folder.join("main.tex")).unwrap(),
        "two"
    );
    assert_eq!(
        fx.app
            .files
            .read(&project.id, &rel("main.tex"))
            .unwrap()
            .revision,
        revision
    );
    // The returned revision is usable straight away, so consecutive autosaves do not conflict.
    fx.app
        .files
        .write(&project.id, &rel("main.tex"), "three", &revision)
        .unwrap();
}

#[test]
fn crlf_files_keep_their_line_endings() {
    let fx = Fixture::new();
    fx.put("crlf.tex", "a\r\nb\r\n");
    fx.put("lf.tex", "a\nb\n");
    let project = fx.open();

    let crlf = fx.app.files.read(&project.id, &rel("crlf.tex")).unwrap();
    assert_eq!(crlf.text, "a\nb\n");
    fx.app
        .files
        .write(&project.id, &rel("crlf.tex"), "a\nb\nc\n", &crlf.revision)
        .unwrap();
    assert_eq!(
        fs::read(fx.folder.join("crlf.tex")).unwrap(),
        b"a\r\nb\r\nc\r\n"
    );

    let lf = fx.app.files.read(&project.id, &rel("lf.tex")).unwrap();
    fx.app
        .files
        .write(&project.id, &rel("lf.tex"), "a\nb\nc\n", &lf.revision)
        .unwrap();
    assert_eq!(fs::read(fx.folder.join("lf.tex")).unwrap(), b"a\nb\nc\n");
}

#[test]
fn a_file_that_is_not_utf8_is_read_only_and_never_overwritten() {
    let fx = Fixture::new();
    let latin1 = b"caf\xe9 \xf1and\xfa".to_vec();
    fx.put("latin1.tex", &latin1);
    let project = fx.open();

    let read = fx.app.files.read(&project.id, &rel("latin1.tex")).unwrap();
    assert!(read.read_only);
    assert!(read.text.contains('\u{fffd}'));

    let error = fx
        .app
        .files
        .write(&project.id, &rel("latin1.tex"), &read.text, &read.revision)
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::ReadOnly);
    assert_eq!(fs::read(fx.folder.join("latin1.tex")).unwrap(), latin1);
}

#[test]
fn trashing_removes_the_entry_and_leaves_nothing_behind() {
    let fx = Fixture::new();
    fx.put("main.tex", "\\documentclass{article}");
    fx.put("notes.tex", "scratch");
    fx.put("old/chapter.tex", "old");
    let project = fx.open();

    fx.app.files.trash(&project.id, &rel("notes.tex")).unwrap();
    fx.app.files.trash(&project.id, &rel("old")).unwrap();

    // The macOS trash leaves a hidden `.DS_Store` behind, which is not a project file.
    let visible: Vec<String> = names(&fx.folder)
        .into_iter()
        .filter(|name| !name.starts_with('.'))
        .collect();
    assert_eq!(visible, ["main.tex"]);
}

#[test]
fn an_external_write_produces_exactly_one_event() {
    let fx = Fixture::new();
    fx.put("main.tex", "one");
    fx.open();
    fx.settle();

    fx.put("main.tex", "two, written by another program");
    let events = fx.events_after_settling(1);

    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].changes.len(), 1);
    assert_eq!(events[0].changes[0].rel, rel("main.tex"));
    assert_eq!(events[0].changes[0].kind, ChangeKind::Changed);
}

#[test]
fn the_applications_own_writes_are_not_reported_back() {
    let fx = Fixture::new();
    fx.put("main.tex", "one");
    let project = fx.open();
    fx.settle();

    let read = fx.app.files.read(&project.id, &rel("main.tex")).unwrap();
    fx.app
        .files
        .write(&project.id, &rel("main.tex"), "two", &read.revision)
        .unwrap();

    assert!(fx.events_after_settling(0).is_empty());
}

#[test]
fn a_removed_file_is_reported_as_removed() {
    let fx = Fixture::new();
    fx.put("a.tex", "x");
    fx.open();
    fx.settle();

    fs::remove_file(fx.folder.join("a.tex")).unwrap();
    let events = fx.events_after_settling(1);

    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].changes[0].kind, ChangeKind::Removed);
}

#[test]
fn hidden_files_never_appear_in_the_tree() {
    let fx = Fixture::new();
    fx.put("main.tex", "x");
    fx.put(".git/config", "x");
    fx.put(".tinteiro/dictionary.txt", "x");
    let project = fx.open();
    assert_eq!(project.tree.len(), 1);
}

#[test]
fn hidden_file_changes_are_not_reported() {
    let fx = Fixture::new();
    // macOS may replay pre-watch writes, so this fixture only starts with hidden files.
    fx.put(".git/config", "x");
    fx.open();
    fx.settle();
    fx.put(".git/HEAD", "ref");
    fx.put("visible.tex", "watched");
    let events = fx.events_after_settling(1);
    let files: Vec<_> = events
        .iter()
        .flat_map(|event| event.changes.iter())
        .map(|change| change.rel.as_str())
        .collect();
    assert!(
        !files.is_empty() && files.iter().all(|file| *file == "visible.tex"),
        "{events:?}"
    );
}

#[test]
fn a_new_file_cannot_replace_an_existing_one() {
    let fx = Fixture::new();
    fx.put("a.tex", "keep me");
    let project = fx.open();

    let error = fx
        .app
        .files
        .create_file(&project.id, &rel("a.tex"))
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::AlreadyExists);
    assert_eq!(
        fs::read_to_string(fx.folder.join("a.tex")).unwrap(),
        "keep me"
    );

    let created = fx
        .app
        .files
        .create_file(&project.id, &rel("b.tex"))
        .unwrap();
    assert_eq!(created.path, rel("b.tex"));
    fx.app
        .files
        .create_dir(&project.id, &rel("sections"))
        .unwrap();
    fx.app
        .files
        .create_file(&project.id, &rel("sections/intro.tex"))
        .unwrap();
    assert!(fx.folder.join("sections/intro.tex").is_file());
}

#[test]
fn renaming_and_moving_never_overwrite_and_never_leave_the_project() {
    let fx = Fixture::new();
    fx.put("a.tex", "a");
    fx.put("b.tex", "b");
    fx.put("dir/inner.tex", "inner");
    let project = fx.open();

    let error = fx
        .app
        .files
        .rename(&project.id, &rel("a.tex"), "b.tex")
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::AlreadyExists);
    assert_eq!(fs::read_to_string(fx.folder.join("b.tex")).unwrap(), "b");

    let error = fx
        .app
        .files
        .rename(&project.id, &rel("a.tex"), "x/y.tex")
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidPath);

    let error = fx
        .app
        .files
        .move_entry(&project.id, &rel("dir"), Some(&rel("dir")))
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidPath);

    let moved = fx
        .app
        .files
        .move_entry(&project.id, &rel("a.tex"), Some(&rel("dir")))
        .unwrap();
    assert_eq!(moved.path, rel("dir/a.tex"));
    let back = fx
        .app
        .files
        .move_entry(&project.id, &rel("dir/a.tex"), None)
        .unwrap();
    assert_eq!(back.path, rel("a.tex"));

    let renamed = fx
        .app
        .files
        .rename(&project.id, &rel("dir"), "chapters")
        .unwrap();
    assert_eq!(renamed.children[0].path, rel("chapters/inner.tex"));
}

#[test]
fn the_main_file_follows_a_rename_and_survives_a_restart() {
    let fx = Fixture::new();
    fx.put("main.tex", "\\documentclass{article}");
    fx.put("other.tex", "\\documentclass{article}");
    let project = fx.open();
    assert_eq!(project.main_file, Some(rel("main.tex")));

    fx.app
        .projects
        .set_main_file(&project.id, &rel("other.tex"))
        .unwrap();
    fx.app
        .files
        .rename(&project.id, &rel("other.tex"), "thesis.tex")
        .unwrap();
    fx.app.projects.close(&project.id);

    let reopened = fx.open();
    assert_eq!(reopened.main_file, Some(rel("thesis.tex")));

    let error = fx
        .app
        .projects
        .set_main_file(&project.id, &rel("missing.tex"))
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[cfg(unix)]
#[test]
fn a_link_that_leaves_the_project_is_refused() {
    let fx = Fixture::new();
    let outside = fx.folder.parent().unwrap().join("secret.tex");
    fs::write(&outside, "private").unwrap();
    std::os::unix::fs::symlink(&outside, fx.folder.join("link.tex")).unwrap();
    fx.put("main.tex", "x");
    let project = fx.open();

    let error = fx
        .app
        .files
        .read(&project.id, &rel("link.tex"))
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::OutsideProject);
    assert_eq!(fs::read_to_string(&outside).unwrap(), "private");
}

#[test]
fn an_unknown_project_is_an_error_not_a_panic() {
    let fx = Fixture::new();
    let error = fx.app.files.read("nope", &rel("a.tex")).unwrap_err();
    assert_eq!(error.code, ErrorCode::UnknownProject);
}

#[test]
fn the_crash_journal_keeps_unsaved_text_until_the_file_is_written() {
    let fx = Fixture::new();
    fx.put("main.tex", "saved");
    fx.put("other.tex", "saved");
    let project = fx.open();

    let read = fx.app.files.read(&project.id, &rel("main.tex")).unwrap();

    fx.app
        .journal
        .write(
            &project.id,
            &rel("main.tex"),
            "unsaved edit",
            Some(&read.revision),
        )
        .unwrap();
    fx.app
        .journal
        .write(&project.id, &rel("other.tex"), "another", None)
        .unwrap();
    let entries = fx.app.journal.recover(&project.id).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].rel, rel("main.tex"));
    assert_eq!(entries[0].text, "unsaved edit");
    assert_eq!(entries[0].base_revision.as_ref(), Some(&read.revision));

    fx.app
        .files
        .write(
            &project.id,
            &rel("main.tex"),
            "unsaved edit",
            &read.revision,
        )
        .unwrap();
    let entries = fx.app.journal.recover(&project.id).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].rel, rel("other.tex"));

    fx.app.journal.discard(&project.id, None).unwrap();
    assert!(fx.app.journal.recover(&project.id).unwrap().is_empty());
}

#[test]
fn the_project_list_orders_pins_first_and_forgets_on_request() {
    let fx = Fixture::new();
    fx.put("main.tex", "\\documentclass{article}");
    let first = fx.open();
    let other = fx.folder.parent().unwrap().join("Otro proyecto");
    fs::create_dir_all(&other).unwrap();
    fx.app.projects.open(other.to_str().unwrap()).unwrap();

    let list = fx.app.projects.list();
    assert_eq!(list.len(), 2);
    assert!(list.iter().all(|project| project.exists));

    fx.app.projects.pin(&first.root, true).unwrap();
    let list = fx.app.projects.list();
    assert_eq!(list[0].path, first.root);
    assert!(list[0].pinned);
    assert_eq!(list[0].main_file, Some(rel("main.tex")));

    fx.app.projects.forget(&first.root).unwrap();
    assert_eq!(fx.app.projects.list().len(), 1);
}

#[test]
fn a_damaged_project_list_is_set_aside_instead_of_overwritten() {
    let sandbox = tempfile::tempdir().unwrap();
    let config = sandbox.path().join("config");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("projects.json"), "{ this is not json").unwrap();
    let dirs = AppDirs {
        config: config.clone(),
        data: sandbox.path().join("data"),
        cache: sandbox.path().join("cache"),
        dictionaries: sandbox.path().join("dictionaries"),
    };
    let app = AppState::new(&dirs, Arc::new(|_| {}), Arc::new(|_| {}));
    assert!(app.projects.list().is_empty());

    let project = sandbox.path().join("p");
    fs::create_dir_all(&project).unwrap();
    app.projects.open(project.to_str().unwrap()).unwrap();

    assert_eq!(
        fs::read_to_string(config.join("projects.json.bak")).unwrap(),
        "{ this is not json"
    );
    assert_eq!(app.projects.list().len(), 1);
}

#[test]
fn the_tree_lists_folders_first_and_classifies_files() {
    let fx = Fixture::new();
    fx.put("zeta.tex", "x");
    fx.put("Alpha.bib", "x");
    fx.put("figures/plot.png", "x");
    let project = fx.open();

    let order: Vec<&str> = project.tree.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(order, ["figures", "Alpha.bib", "zeta.tex"]);
    assert!(project.tree[0].is_dir);
    assert_eq!(project.tree[0].children[0].path, rel("figures/plot.png"));
}

#[test]
fn an_unreadable_project_list_is_never_replaced_by_an_empty_one() {
    let sandbox = tempfile::tempdir().unwrap();
    let config = sandbox.path().join("config");
    // A folder where the file should be: reading it fails with something other than "not found",
    // the same way a file locked by an antivirus scan does.
    fs::create_dir_all(config.join("projects.json")).unwrap();
    let dirs = AppDirs {
        config: config.clone(),
        data: sandbox.path().join("data"),
        cache: sandbox.path().join("cache"),
        dictionaries: sandbox.path().join("dictionaries"),
    };
    let app = AppState::new(&dirs, Arc::new(|_| {}), Arc::new(|_| {}));
    let project = sandbox.path().join("p");
    fs::create_dir_all(&project).unwrap();

    assert!(app.projects.open(project.to_str().unwrap()).is_err());
    assert!(config.join("projects.json").is_dir());
}
