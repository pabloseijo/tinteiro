use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::State;
use tinteiro_core::info::AppInfo;
use ts_rs::TS;

use crate::error::{AppError, AppResult, ErrorCode};

#[derive(Default)]
pub struct PendingDeepLink(pub Mutex<Option<String>>);

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct UpdateCheck {
    pub current: String,
    pub latest: String,
    pub update_available: bool,
    pub release_url: String,
}

#[derive(Deserialize)]
struct GithubLatestRelease {
    tag_name: String,
    html_url: String,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo::current()
}

#[tauri::command]
pub fn take_pending_deep_link(pending: State<'_, PendingDeepLink>) -> Option<String> {
    pending.0.lock().ok().and_then(|mut slot| slot.take())
}

#[tauri::command]
pub async fn check_for_updates() -> AppResult<UpdateCheck> {
    tokio::task::spawn_blocking(check_for_updates_blocking)
        .await
        .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?
}

fn check_for_updates_blocking() -> AppResult<UpdateCheck> {
    let current = AppInfo::current().version;
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout(Duration::from_secs(8))
        .build();
    let resp = agent
        .get("https://api.github.com/repos/pabloseijo/tinteiro/releases/latest")
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", &format!("Tinteiro/{current}"))
        .call()
        .map_err(|e| AppError::new(ErrorCode::Io, format!("update check failed: {e}")))?;
    let release: GithubLatestRelease = resp
        .into_json()
        .map_err(|e| AppError::new(ErrorCode::Io, format!("invalid release metadata: {e}")))?;

    let latest = release.tag_name.trim().trim_start_matches('v').to_owned();
    let default_url = format!("https://github.com/pabloseijo/tinteiro/releases/tag/v{latest}");
    let release_url = if release
        .html_url
        .starts_with("https://github.com/pabloseijo/tinteiro/releases/")
    {
        release.html_url
    } else {
        default_url
    };

    Ok(UpdateCheck {
        update_available: is_newer_semver(&current, &latest),
        current,
        latest,
        release_url,
    })
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let core = raw.trim().trim_start_matches('v').split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer_semver(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer_semver("0.6.1", "0.6.2"));
        assert!(is_newer_semver("0.6.1", "v0.7.0"));
        assert!(is_newer_semver("0.6.1", "1.0.0"));
        assert!(!is_newer_semver("0.6.1", "0.6.1"));
        assert!(!is_newer_semver("0.6.1", "0.6.0"));
        assert!(!is_newer_semver("0.6.1", "not-a-version"));
    }
}
