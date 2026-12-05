use std::sync::Mutex;

use tauri::State;
use tinteiro_core::info::AppInfo;

#[derive(Default)]
pub struct PendingDeepLink(pub Mutex<Option<String>>);

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo::current()
}

#[tauri::command]
pub fn take_pending_deep_link(pending: State<'_, PendingDeepLink>) -> Option<String> {
    pending.0.lock().ok().and_then(|mut slot| slot.take())
}
