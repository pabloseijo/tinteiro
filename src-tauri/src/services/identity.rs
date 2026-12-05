//! Per-project display-name cookies (`project-identities.json`) and read-only institutional
//! configuration (`policy.json`). Zero accounts, emails, passwords, or telemetry.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::adapters::atomic::write_atomic;
use crate::error::{AppError, AppResult, ErrorCode};

const PEER_COLORS: &[&str] = &[
    "#1e66f5", "#40a02b", "#df8e1d", "#8839ef", "#d20f39", "#179299",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "ProjectIdentity.ts")]
pub struct ProjectIdentity {
    pub peer_id: String,
    pub display_name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "IdentityLookup.ts")]
pub struct IdentityLookup {
    pub identity: Option<ProjectIdentity>,
    pub last_display_name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "InstitutionPolicy.ts")]
pub struct InstitutionPolicy {
    #[serde(default)]
    pub organization_name: Option<String>,
    #[serde(default)]
    pub sync_server_url: Option<String>,
    #[serde(default)]
    pub default_locale: Option<String>,
    #[serde(default)]
    pub default_engine: Option<String>,
    #[serde(default)]
    pub extra_template_dirs: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct IdentityStore {
    #[serde(default)]
    last_display_name: Option<String>,
    #[serde(default)]
    projects: BTreeMap<String, ProjectIdentity>,
}

pub struct IdentityService {
    path: PathBuf,
    store: Mutex<IdentityStore>,
}

impl IdentityService {
    pub fn load(path: PathBuf) -> Self {
        let store = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path,
            store: Mutex::new(store),
        }
    }

    pub fn get(&self, key: &str) -> IdentityLookup {
        let guard = self.store.lock().unwrap_or_else(|e| e.into_inner());
        IdentityLookup {
            identity: guard.projects.get(key).cloned(),
            last_display_name: guard.last_display_name.clone(),
        }
    }

    pub fn last_display_name(&self) -> Option<String> {
        let guard = self.store.lock().unwrap_or_else(|e| e.into_inner());
        guard.last_display_name.clone()
    }

    pub fn set(&self, key: &str, display_name: &str) -> AppResult<ProjectIdentity> {
        let key = key.trim();
        let name = display_name.trim();
        if key.is_empty() || name.is_empty() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "project key and display name cannot be empty",
            ));
        }
        let mut guard = self.store.lock().unwrap_or_else(|e| e.into_inner());
        let identity = if let Some(existing) = guard.projects.get(key) {
            ProjectIdentity {
                peer_id: existing.peer_id.clone(),
                display_name: name.to_owned(),
                color: existing.color.clone(),
            }
        } else {
            let token = tinteiro_core::collab::random_token();
            let peer_id = format!("peer-{}", &token[..8]);
            let color = color_for_peer(&peer_id).to_owned();
            ProjectIdentity {
                peer_id,
                display_name: name.to_owned(),
                color,
            }
        };
        guard.last_display_name = Some(name.to_owned());
        guard.projects.insert(key.to_owned(), identity.clone());
        self.save_locked(&guard)?;
        Ok(identity)
    }

    pub fn clear(&self, key: Option<&str>) -> AppResult<()> {
        let mut guard = self.store.lock().unwrap_or_else(|e| e.into_inner());
        match key {
            Some(k) => {
                guard.projects.remove(k);
            }
            None => {
                guard.projects.clear();
                guard.last_display_name = None;
            }
        }
        self.save_locked(&guard)
    }

    fn save_locked(&self, store: &IdentityStore) -> AppResult<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let bytes = serde_json::to_vec_pretty(store).map_err(std::io::Error::other)?;
        write_atomic(&self.path, &bytes)?;
        Ok(())
    }
}

fn color_for_peer(peer_id: &str) -> &'static str {
    let sum: usize = peer_id.bytes().map(usize::from).sum();
    PEER_COLORS[sum % PEER_COLORS.len()]
}

/// Loads an optional read-only institutional `policy.json` from `override_path`,
/// `TINTEIRO_POLICY_PATH`, or the OS shared application-support directory.
pub fn load_institution_policy(override_path: Option<&Path>) -> Option<InstitutionPolicy> {
    let candidate = override_path
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("TINTEIRO_POLICY_PATH").map(PathBuf::from))
        .or_else(default_system_policy_path)?;
    let bytes = fs::read(candidate).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn default_system_policy_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("ProgramData")
            .map(PathBuf::from)
            .map(|p| p.join("Tinteiro").join("policy.json"))
    }
    #[cfg(target_os = "macos")]
    {
        Some(PathBuf::from(
            "/Library/Application Support/Tinteiro/policy.json",
        ))
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        Some(PathBuf::from("/etc/tinteiro/policy.json"))
    }
}

/// Escapes LaTeX special characters in a user display name before inserting into `\author{...}`.
pub fn escape_latex_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '$' => out.push_str("\\$"),
            '&' => out.push_str("\\&"),
            '#' => out.push_str("\\#"),
            '_' => out.push_str("\\_"),
            '%' => out.push_str("\\%"),
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_all_latex_special_characters() {
        let raw = r"Ana & B_1 #2 $3 %4 {5} ^6 ~7 \8";
        let escaped = escape_latex_text(raw);
        assert_eq!(
            escaped,
            r"Ana \& B\_1 \#2 \$3 \%4 \{5\} \textasciicircum{}6 \textasciitilde{}7 \textbackslash{}8"
        );
    }
}
