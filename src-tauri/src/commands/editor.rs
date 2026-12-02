use tinteiro_core::folding::fold_lines;

#[tauri::command]
pub async fn latex_folds(text: String) -> Vec<(u32, u32)> {
    fold_lines(&text)
}
