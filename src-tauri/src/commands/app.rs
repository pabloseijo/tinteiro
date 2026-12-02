use tinteiro_core::info::AppInfo;

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo::current()
}
