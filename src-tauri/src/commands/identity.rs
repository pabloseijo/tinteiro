use tauri::State;

use crate::error::AppResult;
use crate::services::identity::{IdentityLookup, InstitutionPolicy, ProjectIdentity};
use crate::state::AppState;

#[tauri::command]
pub async fn project_identity_get(
    state: State<'_, AppState>,
    key: String,
) -> AppResult<IdentityLookup> {
    Ok(state.identities.get(&key))
}

#[tauri::command]
pub async fn project_identity_set(
    state: State<'_, AppState>,
    key: String,
    display_name: String,
) -> AppResult<ProjectIdentity> {
    state.identities.set(&key, &display_name)
}

#[tauri::command]
pub async fn project_identity_clear(
    state: State<'_, AppState>,
    key: Option<String>,
) -> AppResult<()> {
    state.identities.clear(key.as_deref())
}

#[tauri::command]
pub async fn policy_get(state: State<'_, AppState>) -> AppResult<Option<InstitutionPolicy>> {
    Ok(state.policy.clone())
}
