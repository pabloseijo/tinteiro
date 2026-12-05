//! Personal multi-device encrypted project catalogue ("Cloud Vault") stored on `tinteiro-sync`.
//! Zero accounts, emails, or passwords: devices pair by pasting a single `tinteiro://vault/...`
//! link whose `#fragment` holds the client-side `XChaCha20-Poly1305` key and bearer token.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tinteiro_core::collab::{
    decode_b64, decrypt_blob, encode_b64, encrypt_blob, random_key_32, random_token, sha256_hex,
};
use ts_rs::TS;

use super::now_seconds;
use crate::adapters::atomic::write_atomic;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::services::projects::ProjectService;
use crate::services::share::ShareService;
use crate::session::lock;

const VAULT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "VaultProjectEntry.ts")]
pub struct VaultProjectEntry {
    pub room_id: String,
    pub name: String,
    pub invite_link: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[ts(type = "number")]
    pub updated_at: u64,
    #[serde(default)]
    pub local_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "VaultStatus.ts")]
pub struct VaultStatus {
    pub server_url: String,
    pub vault_id: String,
    pub sync_link: String,
    pub sync_root: String,
    pub projects: Vec<VaultProjectEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredVaultConfig {
    version: u32,
    server_url: String,
    vault_id: String,
    key_b64: String,
    token: String,
    sync_root: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct VaultCatalog {
    version: u32,
    #[serde(default)]
    projects: Vec<VaultProjectEntry>,
}

#[derive(Serialize)]
struct VerifiersBody {
    admin_hash: String,
    editor_hash: String,
    commenter_hash: String,
    viewer_hash: String,
}

#[derive(Serialize)]
struct PutRoomBody {
    verifiers: VerifiersBody,
    snapshot_b64: String,
    comments_b64: Option<String>,
}

#[derive(Deserialize)]
struct RemoteRoomState {
    snapshot_b64: Option<String>,
}

fn http_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(30))
            .timeout_write(Duration::from_secs(30))
            .build()
    })
}

pub struct VaultService {
    config_path: PathBuf,
    default_sync_root: PathBuf,
    projects: Arc<ProjectService>,
    share: Arc<ShareService>,
    op_lock: Mutex<()>,
}

impl VaultService {
    pub fn new(
        config_path: PathBuf,
        default_sync_root: PathBuf,
        projects: Arc<ProjectService>,
        share: Arc<ShareService>,
    ) -> Self {
        Self {
            config_path,
            default_sync_root,
            projects,
            share,
            op_lock: Mutex::new(()),
        }
    }

    pub fn status(&self) -> AppResult<Option<VaultStatus>> {
        let _guard = lock(&self.op_lock);
        let Some(cfg) = self.read_config()? else {
            return Ok(None);
        };
        let catalog = fetch_catalog(&cfg).unwrap_or_default();
        Ok(Some(self.build_status(&cfg, catalog)))
    }

    /// Creates a new personal E2EE cloud vault on `server_url`.
    pub fn create(&self, server_url: &str, sync_root: Option<&str>) -> AppResult<VaultStatus> {
        let _guard = lock(&self.op_lock);
        let base = server_url.trim().trim_end_matches('/').to_owned();
        if base.is_empty() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "sync server URL cannot be empty",
            ));
        }
        let vault_id = format!("v-{}", &random_token()[..16]);
        let key = random_key_32();
        let token = random_token();
        let root_dir = resolve_sync_root(sync_root, &self.default_sync_root);
        let cfg = StoredVaultConfig {
            version: VAULT_VERSION,
            server_url: base,
            vault_id,
            key_b64: encode_b64(&key),
            token,
            sync_root: root_dir.to_string_lossy().into_owned(),
        };
        let catalog = VaultCatalog {
            version: VAULT_VERSION,
            projects: Vec::new(),
        };
        upload_catalog(&cfg, &catalog)?;
        self.write_config(&cfg)?;
        Ok(self.build_status(&cfg, catalog))
    }

    /// Connects this device to an existing personal E2EE cloud vault via its `tinteiro://vault/...` link.
    pub fn connect(&self, sync_link: &str, sync_root: Option<&str>) -> AppResult<VaultStatus> {
        let _guard = lock(&self.op_lock);
        let (server_url, vault_id, key_b64, token) = parse_vault_link(sync_link)?;
        let root_dir = resolve_sync_root(sync_root, &self.default_sync_root);
        let cfg = StoredVaultConfig {
            version: VAULT_VERSION,
            server_url,
            vault_id,
            key_b64,
            token,
            sync_root: root_dir.to_string_lossy().into_owned(),
        };
        let catalog = fetch_catalog(&cfg)?;
        self.write_config(&cfg)?;
        Ok(self.build_status(&cfg, catalog))
    }

    /// Publishes a local project to the connected cloud vault (sharing it to the vault's
    /// `tinteiro-sync` server if it is not already shared) so other paired devices see it.
    pub fn publish_project(&self, project_path: &str) -> AppResult<VaultStatus> {
        let _guard = lock(&self.op_lock);
        let cfg = self
            .read_config()?
            .ok_or_else(|| AppError::new(ErrorCode::NotFound, "cloud vault is not connected"))?;
        let snapshot = self.projects.open(project_path)?;
        let share_status = match self.share.status(&snapshot.id)? {
            Some(existing) if existing.editor_link.is_some() => existing,
            _ => self.share.create(&snapshot.id, &cfg.server_url)?,
        };
        let invite_link = share_status
            .editor_link
            .ok_or_else(|| AppError::new(ErrorCode::Io, "missing editor invite link"))?;

        let summary = self
            .projects
            .list()
            .into_iter()
            .find(|p| p.path == snapshot.root);
        let entry = VaultProjectEntry {
            room_id: share_status.room_id,
            name: snapshot.name,
            invite_link,
            tags: summary.map(|s| s.tags).unwrap_or_default(),
            updated_at: now_seconds(),
            local_path: Some(snapshot.root),
        };

        let mut catalog = fetch_catalog(&cfg).unwrap_or(VaultCatalog {
            version: VAULT_VERSION,
            projects: Vec::new(),
        });
        catalog.version = VAULT_VERSION;
        if let Some(existing) = catalog
            .projects
            .iter_mut()
            .find(|p| p.room_id == entry.room_id)
        {
            *existing = entry;
        } else {
            catalog.projects.push(entry);
        }
        // Strip machine-specific `local_path` before encrypting and uploading to the server.
        let mut wire_catalog = catalog.clone();
        for p in &mut wire_catalog.projects {
            p.local_path = None;
        }
        upload_catalog(&cfg, &wire_catalog)?;
        Ok(self.build_status(&cfg, catalog))
    }

    /// Downloads a cloud-only project into `<sync_root>/<name>` (or returns its existing local path
    /// if already downloaded on this device).
    pub fn pull_project(&self, room_id: &str) -> AppResult<PathBuf> {
        let _guard = lock(&self.op_lock);
        let cfg = self
            .read_config()?
            .ok_or_else(|| AppError::new(ErrorCode::NotFound, "cloud vault is not connected"))?;
        let local_by_room = self.scan_local_rooms();
        if let Some(existing) = local_by_room.get(room_id) {
            return Ok(PathBuf::from(existing));
        }

        let catalog = fetch_catalog(&cfg)?;
        let entry = catalog
            .projects
            .into_iter()
            .find(|p| p.room_id == room_id)
            .ok_or_else(|| {
                AppError::new(
                    ErrorCode::NotFound,
                    format!("project `{room_id}` not found in cloud vault"),
                )
            })?;

        let sync_root = PathBuf::from(&cfg.sync_root);
        fs::create_dir_all(&sync_root)?;
        let folder_name = sanitize_folder_name(&entry.name);
        let mut dest = sync_root.join(&folder_name);
        if dest.exists() {
            let short = &entry.room_id[..entry.room_id.len().min(8)];
            dest = sync_root.join(format!("{folder_name}-{short}"));
        }
        self.share.join_into(&entry.invite_link, &dest)
    }

    pub fn disconnect(&self) -> AppResult<()> {
        let _guard = lock(&self.op_lock);
        if self.config_path.is_file() {
            fs::remove_file(&self.config_path)?;
        }
        Ok(())
    }

    fn build_status(&self, cfg: &StoredVaultConfig, mut catalog: VaultCatalog) -> VaultStatus {
        let local_by_room = self.scan_local_rooms();
        for entry in &mut catalog.projects {
            entry.local_path = local_by_room.get(&entry.room_id).cloned();
        }
        catalog
            .projects
            .sort_by_key(|a| std::cmp::Reverse(a.updated_at));
        VaultStatus {
            server_url: cfg.server_url.clone(),
            vault_id: cfg.vault_id.clone(),
            sync_link: format_vault_link(&cfg.server_url, &cfg.vault_id, &cfg.key_b64, &cfg.token),
            sync_root: cfg.sync_root.clone(),
            projects: catalog.projects,
        }
    }

    /// Maps `room_id -> local_path` for projects already present on this machine.
    fn scan_local_rooms(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for summary in self.projects.list() {
            let collab_file = Path::new(&summary.path)
                .join(".tinteiro")
                .join("collab.json");
            if let Ok(bytes) = fs::read(collab_file)
                && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes)
                && let Some(room_id) = val.get("room_id").and_then(|v| v.as_str())
            {
                map.insert(room_id.to_owned(), summary.path);
            }
        }
        map
    }

    fn read_config(&self) -> AppResult<Option<StoredVaultConfig>> {
        match fs::read(&self.config_path) {
            Ok(bytes) => {
                let parsed = serde_json::from_slice(&bytes)
                    .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
                Ok(Some(parsed))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn write_config(&self, cfg: &StoredVaultConfig) -> AppResult<()> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let bytes = serde_json::to_vec_pretty(cfg).map_err(std::io::Error::other)?;
        write_atomic(&self.config_path, &bytes)?;
        Ok(())
    }
}

fn resolve_sync_root(requested: Option<&str>, default_root: &Path) -> PathBuf {
    requested
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| default_root.to_path_buf())
}

fn sanitize_folder_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '-'
            } else {
                c
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        "project".to_owned()
    } else {
        cleaned
    }
}

pub fn format_vault_link(server_url: &str, vault_id: &str, key_b64: &str, token: &str) -> String {
    let encoded_server = encode_b64(server_url.trim_end_matches('/').as_bytes());
    format!("tinteiro://vault/{encoded_server}/{vault_id}#{key_b64}:{token}")
}

pub fn parse_vault_link(link: &str) -> AppResult<(String, String, String, String)> {
    let trimmed = link.trim();
    let rest = trimmed.strip_prefix("tinteiro://vault/").ok_or_else(|| {
        AppError::new(
            ErrorCode::InvalidPath,
            "invalid cloud vault link (expected tinteiro://vault/...)",
        )
    })?;
    let (path_part, fragment) = rest
        .split_once('#')
        .ok_or_else(|| AppError::new(ErrorCode::InvalidPath, "cloud vault link missing key"))?;
    let (encoded_server, vault_id) = path_part
        .split_once('/')
        .ok_or_else(|| AppError::new(ErrorCode::InvalidPath, "malformed cloud vault link"))?;
    let (key_b64, token) = fragment
        .split_once(':')
        .ok_or_else(|| AppError::new(ErrorCode::InvalidPath, "malformed cloud vault secret"))?;
    let server_bytes = decode_b64(encoded_server)
        .map_err(|e| AppError::new(ErrorCode::InvalidPath, e.to_string()))?;
    let server_url = String::from_utf8(server_bytes)
        .map_err(|e| AppError::new(ErrorCode::InvalidPath, e.to_string()))?;
    // Validate key is 32 bytes.
    let key_bytes =
        decode_b64(key_b64).map_err(|e| AppError::new(ErrorCode::InvalidPath, e.to_string()))?;
    if key_bytes.len() != 32 || vault_id.is_empty() || token.is_empty() {
        return Err(AppError::new(
            ErrorCode::InvalidPath,
            "invalid cloud vault key or token",
        ));
    }
    Ok((
        server_url,
        vault_id.to_owned(),
        key_b64.to_owned(),
        token.to_owned(),
    ))
}

fn parse_key_32(key_b64: &str) -> AppResult<[u8; 32]> {
    let bytes = decode_b64(key_b64).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    bytes
        .try_into()
        .map_err(|_| AppError::new(ErrorCode::Io, "invalid 32-byte vault key"))
}

fn upload_catalog(cfg: &StoredVaultConfig, catalog: &VaultCatalog) -> AppResult<()> {
    let key = parse_key_32(&cfg.key_b64)?;
    let plain = serde_json::to_vec(catalog).map_err(std::io::Error::other)?;
    let enc =
        encrypt_blob(&key, &plain).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    let hash = sha256_hex(cfg.token.as_bytes());
    let url = format!("{}/v1/rooms/{}", cfg.server_url, cfg.vault_id);
    http_agent()
        .put(&url)
        .set("Authorization", &format!("Bearer {}", cfg.token))
        .send_json(PutRoomBody {
            verifiers: VerifiersBody {
                admin_hash: hash.clone(),
                editor_hash: hash.clone(),
                commenter_hash: hash.clone(),
                viewer_hash: hash,
            },
            snapshot_b64: encode_b64(&enc),
            comments_b64: None,
        })
        .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    Ok(())
}

fn fetch_catalog(cfg: &StoredVaultConfig) -> AppResult<VaultCatalog> {
    let key = parse_key_32(&cfg.key_b64)?;
    let url = format!("{}/v1/rooms/{}", cfg.server_url, cfg.vault_id);
    let remote: RemoteRoomState = http_agent()
        .get(&url)
        .set("Authorization", &format!("Bearer {}", cfg.token))
        .call()
        .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?
        .into_json()
        .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    let Some(snap_b64) = remote.snapshot_b64 else {
        return Ok(VaultCatalog::default());
    };
    let cipher = decode_b64(&snap_b64).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    let plain =
        decrypt_blob(&key, &cipher).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    serde_json::from_slice(&plain).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))
}
