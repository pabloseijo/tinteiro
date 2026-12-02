use tauri::State;

use crate::error::AppResult;
use crate::model::CompileOptions;
use crate::state::AppState;

#[tauri::command]
pub async fn compile(
    state: State<'_, AppState>,
    id: String,
    options: CompileOptions,
) -> AppResult<u32> {
    state.compile.compile(&id, options)
}

#[tauri::command]
pub async fn cancel_compile(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.compile.cancel(&id);
    Ok(())
}
