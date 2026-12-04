//! Local Hunspell dictionaries and a shared project word list.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use spellbook::Dictionary;
use tinteiro_core::spelling::words;
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;

use crate::adapters::atomic::{write_atomic, write_atomic_checked};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::session::{Session, Sessions, lock};

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Hash, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SpellLanguage {
    En,
    Es,
    Gl,
}

impl SpellLanguage {
    fn filename(self) -> &'static str {
        match self {
            Self::En => "en.json",
            Self::Es => "es.json",
            Self::Gl => "gl.json",
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct Misspelling {
    pub from: u32,
    pub to: u32,
}

#[derive(Serialize, Deserialize)]
struct HunspellFiles {
    aff: String,
    dic: String,
}

pub struct SpellService {
    directory: PathBuf,
    bundled: PathBuf,
    sessions: Arc<Sessions>,
    dictionaries: Mutex<HashMap<SpellLanguage, Arc<Dictionary>>>,
}

impl SpellService {
    pub fn new(directory: PathBuf, bundled: PathBuf, sessions: Arc<Sessions>) -> Self {
        Self {
            directory,
            bundled,
            sessions,
            dictionaries: Mutex::default(),
        }
    }

    pub fn installed(&self, language: SpellLanguage) -> bool {
        self.directory.join(language.filename()).is_file() || self.bundled_aff(language).is_file()
    }

    fn bundled_aff(&self, language: SpellLanguage) -> PathBuf {
        self.bundled.join(match language {
            SpellLanguage::En => "en_US.aff",
            SpellLanguage::Es => "es_ES.aff",
            SpellLanguage::Gl => "gl_ES.aff",
        })
    }

    pub fn import(&self, language: SpellLanguage, aff: &Path) -> AppResult<()> {
        if aff
            .extension()
            .and_then(|ext| ext.to_str())
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("aff"))
        {
            return Err(invalid_dictionary("Select a .aff file"));
        }
        let files = HunspellFiles {
            aff: read_import(aff)?,
            dic: read_import(&aff.with_extension("dic"))?,
        };
        let parsed = parse(&files)?;
        let mut cache = lock(&self.dictionaries);
        fs::create_dir_all(&self.directory)?;
        write_atomic(
            &self.directory.join(language.filename()),
            &serde_json::to_vec(&files).map_err(io::Error::other)?,
        )?;
        cache.insert(language, parsed);
        Ok(())
    }

    fn dictionary(&self, language: SpellLanguage) -> AppResult<Option<Arc<Dictionary>>> {
        let mut cache = lock(&self.dictionaries);
        if let Some(dict) = cache.get(&language) {
            return Ok(Some(dict.clone()));
        }
        // An imported dictionary replaces the bundled one for its language.
        let files = match fs::read(self.directory.join(language.filename())) {
            Ok(raw) => serde_json::from_slice(&raw)
                .map_err(|error| invalid_dictionary(error.to_string()))?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let aff = self.bundled_aff(language);
                if !aff.is_file() {
                    return Ok(None);
                }
                HunspellFiles {
                    aff: read_import(&aff)?,
                    dic: read_import(&aff.with_extension("dic"))?,
                }
            }
            Err(error) => return Err(error.into()),
        };
        let parsed = parse(&files)?;
        cache.insert(language, parsed.clone());
        Ok(Some(parsed))
    }

    pub fn check(
        &self,
        project: &str,
        language: SpellLanguage,
        source: &str,
    ) -> AppResult<Vec<Misspelling>> {
        let session = self.sessions.get(project)?;
        let Some(dictionary) = self.dictionary(language)? else {
            return Ok(Vec::new());
        };
        let (_, text) = project_words_file(&session)?;
        let known: HashSet<_> = text
            .lines()
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .map(normalize_word)
            .collect();
        let mut checked = HashMap::new();
        Ok(words(source)
            .into_iter()
            .filter_map(|(from, to, word)| {
                let correct = checked.entry(word).or_insert_with(|| {
                    let word: String = word.nfc().collect();
                    known.contains(&normalize_word(&word)) || dictionary.check(&word)
                });
                (!*correct).then_some(Misspelling { from, to })
            })
            .collect())
    }

    pub fn suggest(&self, language: SpellLanguage, word: &str) -> AppResult<Vec<String>> {
        let mut results = Vec::new();
        if valid_word(word)
            && let Some(dictionary) = self.dictionary(language)?
        {
            dictionary.suggest(&word.nfc().collect::<String>(), &mut results);
            results.truncate(6);
        }
        Ok(results)
    }

    pub fn add_word(&self, project: &str, word: &str) -> AppResult<()> {
        if !valid_word(word) {
            return Err(invalid_dictionary("Expected one word"));
        }
        let word = normalize_word(word);
        let session = self.sessions.get(project)?;
        let _guard = lock(&session.write_lock);
        let (path, previous) = project_words_file(&session)?;
        if previous
            .lines()
            .any(|entry| normalize_word(entry.trim()) == word)
        {
            return Ok(());
        }
        fs::create_dir_all(path.parent().expect("dictionary has a parent"))?;
        let mut text = previous.clone();
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&word);
        text.push('\n');
        write_atomic_checked(&path, text.as_bytes(), |_| {
            if project_words_file(&session).is_ok_and(|(_, current)| current == previous) {
                Ok(())
            } else {
                Err(io::Error::other("Project dictionary changed during save"))
            }
        })?;
        Ok(())
    }
}

fn read_import(path: &Path) -> AppResult<String> {
    fs::read_to_string(path)
        .map_err(|error| invalid_dictionary(format!("{}: {error}", path.display())))
}

fn parse(files: &HunspellFiles) -> AppResult<Arc<Dictionary>> {
    Dictionary::new(
        files.aff.trim_start_matches('\u{feff}'),
        files.dic.trim_start_matches('\u{feff}'),
    )
    .map(Arc::new)
    .map_err(|error| invalid_dictionary(error.to_string()))
}

fn invalid_dictionary(detail: impl Into<String>) -> AppError {
    let mut error = AppError::new(ErrorCode::Io, detail);
    error.message_key = "spell.invalidDictionary".into();
    error
}

fn normalize_word(word: &str) -> String {
    word.to_lowercase().nfc().collect()
}

fn valid_word(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= spellbook::MAX_WORD_LEN
        && !word.chars().any(|ch| ch.is_whitespace() || ch.is_control())
}

fn project_words_file(session: &Session) -> AppResult<(PathBuf, String)> {
    let directory = session.root.join(".tinteiro");
    let file = directory.join("dictionary.txt");
    for (path, directory) in [(directory.as_path(), true), (file.as_path(), false)] {
        match fs::symlink_metadata(path) {
            Ok(metadata)
                if (directory && metadata.is_dir()) || (!directory && metadata.is_file()) => {}
            Ok(_) => {
                return Err(AppError::new(
                    ErrorCode::InvalidPath,
                    path.display().to_string(),
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok((file.clone(), String::new()));
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok((file.clone(), fs::read_to_string(file)?))
}
