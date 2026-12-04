use std::path::Path;

use tauri::State;
use tinteiro_core::folding::fold_lines;

use crate::error::AppResult;
use crate::services::spelling::{Misspelling, SpellLanguage};
use crate::state::AppState;

#[tauri::command]
pub async fn latex_folds(text: String) -> Vec<(u32, u32)> {
    fold_lines(&text)
}

#[tauri::command]
pub async fn spell_installed(
    state: State<'_, AppState>,
    language: SpellLanguage,
) -> AppResult<bool> {
    Ok(state.spell.installed(language))
}

#[tauri::command]
pub async fn spell_import(
    state: State<'_, AppState>,
    language: SpellLanguage,
    aff: String,
) -> AppResult<()> {
    state.spell.import(language, Path::new(&aff))
}

#[tauri::command]
pub async fn spell_check(
    state: State<'_, AppState>,
    id: String,
    language: SpellLanguage,
    text: String,
) -> AppResult<Vec<Misspelling>> {
    state.spell.check(&id, language, &text)
}

#[tauri::command]
pub async fn spell_suggest(
    state: State<'_, AppState>,
    language: SpellLanguage,
    word: String,
) -> AppResult<Vec<String>> {
    state.spell.suggest(language, &word)
}

#[tauri::command]
pub async fn spell_add_word(state: State<'_, AppState>, id: String, word: String) -> AppResult<()> {
    state.spell.add_word(&id, &word)
}
