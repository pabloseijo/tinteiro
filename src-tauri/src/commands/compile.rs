use tauri::State;
use tauri::ipc::Response;
use tinteiro_core::paths::RelPath;
use tinteiro_core::synctex::{PdfRect, SourcePos};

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

#[tauri::command]
pub async fn read_output_pdf(
    state: State<'_, AppState>,
    id: String,
    compile: u32,
) -> AppResult<Response> {
    state.compile.read_pdf(&id, compile).map(Response::new)
}

#[tauri::command]
pub async fn synctex_forward(
    state: State<'_, AppState>,
    id: String,
    compile: u32,
    rel: RelPath,
    line: u32,
) -> AppResult<Vec<PdfRect>> {
    Ok(state.compile.synctex_forward(&id, compile, &rel, line))
}

#[tauri::command]
pub async fn synctex_inverse(
    state: State<'_, AppState>,
    id: String,
    compile: u32,
    page: u32,
    x: f64,
    y: f64,
) -> AppResult<Option<SourcePos>> {
    Ok(state.compile.synctex_inverse(&id, compile, page, x, y))
}
