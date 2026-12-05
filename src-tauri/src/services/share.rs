//! Asynchronous + real-time end-to-end encrypted project sharing (`tinteiro-sync` client).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tinteiro_core::collab::{
    CollabDoc, InviteLink, ShareRole, decode_b64, decrypt_blob, encode_b64, encrypt_blob,
    random_key_32, random_room_id, random_token, sha256_hex,
};
use tinteiro_core::comments::{COMMENTS_VERSION, Comment, CommentsFile};
use tinteiro_core::paths::RelPath;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use ts_rs::TS;

use super::history::HistoryService;
use super::projects::EventSink;
use crate::adapters::atomic::write_atomic;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::model::{ChangeKind, FsChange, FsChanged, Revision};
use crate::session::{Session, Sessions, lock};
use crate::tree;

const COLLAB_VERSION: u32 = 1;
const MAX_TEXT_FILE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_BINARY_FILE_BYTES: u64 = 25 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ShareStatus {
    pub server_url: String,
    pub room_id: String,
    pub role: ShareRole,
    pub editor_link: Option<String>,
    pub commenter_link: Option<String>,
    pub viewer_link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CollabPeer {
    pub peer_id: String,
    pub display_name: String,
    pub color: String,
    pub file: Option<RelPath>,
    pub head: u32,
    pub anchor: u32,
}

#[derive(Debug, Clone)]
pub enum CollabEvent {
    Awareness { project: String, peer: CollabPeer },
    RemoteUpdate { project: String },
}

pub type CollabSink = Arc<dyn Fn(CollabEvent) + Send + Sync>;

#[derive(Serialize, Deserialize)]
struct StoredCollab {
    version: u32,
    server_url: String,
    room_id: String,
    role: ShareRole,
    key_b64: String,
    token: String,
    #[serde(default)]
    editor_token: Option<String>,
    #[serde(default)]
    commenter_token: Option<String>,
    #[serde(default)]
    viewer_token: Option<String>,
    doc_state_b64: String,
    applied_updates: usize,
}

#[derive(Serialize, Deserialize)]
struct ServerVerifiers {
    admin_hash: String,
    editor_hash: String,
    commenter_hash: String,
    viewer_hash: String,
}

#[derive(Serialize)]
struct CreateRoomBody {
    verifiers: ServerVerifiers,
    snapshot_b64: String,
    comments_b64: Option<String>,
}

#[derive(Serialize)]
struct AppendUpdateBody {
    update_b64: String,
}

#[derive(Serialize)]
struct PutCommentsBody {
    comments_b64: String,
}

#[derive(Deserialize)]
struct RemoteRoomState {
    snapshot_b64: Option<String>,
    updates_b64: Vec<String>,
    comments_b64: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum WsFrame {
    Delta { payload_b64: String },
    Comments { payload_b64: String },
    Awareness { payload_b64: String },
}

#[allow(deprecated)]
fn ensure_rustls_provider() {
    static INIT: OnceLock<()> = OnceLock::new();
    INIT.get_or_init(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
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

struct LiveConn {
    tx: mpsc::UnboundedSender<String>,
    room_key: [u8; 32],
    abort: tokio::task::JoinHandle<()>,
}

pub struct ShareService {
    sessions: Arc<Sessions>,
    history: Arc<HistoryService>,
    fs_sink: EventSink,
    collab_sink: CollabSink,
    sync_lock: Mutex<()>,
    live_senders: Arc<Mutex<HashMap<String, LiveConn>>>,
}

impl ShareService {
    pub fn new(
        sessions: Arc<Sessions>,
        history: Arc<HistoryService>,
        fs_sink: EventSink,
        collab_sink: CollabSink,
    ) -> Self {
        ensure_rustls_provider();
        Self {
            sessions,
            history,
            fs_sink,
            collab_sink,
            sync_lock: Mutex::new(()),
            live_senders: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn status(&self, project_id: &str) -> AppResult<Option<ShareStatus>> {
        let session = self.sessions.get(project_id)?;
        let Some(stored) = read_collab(&session.root)? else {
            return Ok(None);
        };
        Ok(Some(status_from_stored(&stored)?))
    }

    pub fn create(&self, project_id: &str, server_url: &str) -> AppResult<ShareStatus> {
        let clean_server = server_url.trim().trim_end_matches('/').to_owned();
        if !clean_server.starts_with("http://") && !clean_server.starts_with("https://") {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "sync server URL must start with http:// or https://",
            ));
        }
        let session = self.sessions.get(project_id)?;
        let _ = self.history.snapshot(project_id, "Before share");

        let room_id = random_room_id();
        let room_key = random_key_32();
        let admin_token = random_token();
        let editor_token = random_token();
        let commenter_token = random_token();
        let viewer_token = random_token();

        let doc = CollabDoc::new();
        let mut pending_blobs: Vec<(String, Vec<u8>)> = Vec::new();
        let entries = tree::list(&session.root)?;
        for rel in tree::files(&entries) {
            let full = tree::path_of(&session.root, &rel);
            let Ok(meta) = fs::metadata(&full) else {
                continue;
            };
            if meta.len() > MAX_BINARY_FILE_BYTES {
                continue;
            }
            let Ok(bytes) = fs::read(&full) else {
                continue;
            };
            if meta.len() <= MAX_TEXT_FILE_BYTES
                && let Ok(text) = std::str::from_utf8(&bytes)
            {
                doc.set_text_file(&rel, text);
            } else {
                let cipher = encrypt_blob(&room_key, &bytes)
                    .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
                let hash = sha256_hex(&cipher);
                doc.set_binary_file(&rel, &hash);
                pending_blobs.push((hash, cipher));
            }
        }

        let state_bytes = doc.encode_state();
        let enc_snapshot = encrypt_blob(&room_key, &state_bytes)
            .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
        let comments_b64 = encrypt_local_comments(&session.root, &room_key)?;

        let verifiers = ServerVerifiers {
            admin_hash: sha256_hex(admin_token.as_bytes()),
            editor_hash: sha256_hex(editor_token.as_bytes()),
            commenter_hash: sha256_hex(commenter_token.as_bytes()),
            viewer_hash: sha256_hex(viewer_token.as_bytes()),
        };

        let room_url = format!("{clean_server}/v1/rooms/{room_id}");
        http_agent()
            .put(&room_url)
            .set("Authorization", &format!("Bearer {admin_token}"))
            .send_json(CreateRoomBody {
                verifiers,
                snapshot_b64: encode_b64(&enc_snapshot),
                comments_b64,
            })
            .map_err(http_err)?;

        for (hash, cipher) in pending_blobs {
            let blob_url = format!("{room_url}/blobs/{hash}");
            http_agent()
                .put(&blob_url)
                .set("Authorization", &format!("Bearer {admin_token}"))
                .set("Content-Type", "application/octet-stream")
                .send_bytes(&cipher)
                .map_err(http_err)?;
        }

        let stored = StoredCollab {
            version: COLLAB_VERSION,
            server_url: clean_server,
            room_id,
            role: ShareRole::Admin,
            key_b64: encode_b64(&room_key),
            token: admin_token,
            editor_token: Some(editor_token),
            commenter_token: Some(commenter_token),
            viewer_token: Some(viewer_token),
            doc_state_b64: encode_b64(&state_bytes),
            applied_updates: 0,
        };
        write_collab(&session.root, &stored)?;
        status_from_stored(&stored)
    }

    /// Joins a shared room into a new or empty destination folder — works even when the creator
    /// is completely offline.
    pub fn join_into(&self, invite_raw: &str, destination: &Path) -> AppResult<PathBuf> {
        let invite = InviteLink::decode(invite_raw)
            .map_err(|e| AppError::new(ErrorCode::InvalidPath, e.to_string()))?;
        if destination.exists() {
            if !destination.is_dir() {
                return Err(AppError::new(
                    ErrorCode::AlreadyExists,
                    "destination is not a folder",
                ));
            }
            if fs::read_dir(destination)?.next().is_some() {
                return Err(AppError::new(
                    ErrorCode::AlreadyExists,
                    "destination folder must be empty",
                ));
            }
        } else {
            fs::create_dir_all(destination)?;
        }

        let room_url = format!("{}/v1/rooms/{}", invite.server_url, invite.room_id);
        let remote: RemoteRoomState = http_agent()
            .get(&room_url)
            .set("Authorization", &format!("Bearer {}", invite.token))
            .call()
            .map_err(http_err)?
            .into_json()
            .map_err(std::io::Error::other)?;

        let doc = CollabDoc::new();
        if let Some(snap_b64) = &remote.snapshot_b64 {
            let plain = decrypt_frame(&invite.room_key, snap_b64)?;
            doc.apply_update(&plain)
                .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
        }
        for upd_b64 in &remote.updates_b64 {
            let plain = decrypt_frame(&invite.room_key, upd_b64)?;
            doc.apply_update(&plain)
                .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
        }

        for (rel, content) in doc.text_files() {
            let target = tree::path_of(destination, &rel);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            write_atomic(&target, content.as_bytes())?;
        }

        for (rel, hash) in doc.binary_files() {
            if !valid_hex_hash(&hash) {
                return Err(AppError::new(ErrorCode::InvalidPath, "invalid blob hash"));
            }
            let blob_url = format!("{room_url}/blobs/{hash}");
            let reader = http_agent()
                .get(&blob_url)
                .set("Authorization", &format!("Bearer {}", invite.token))
                .call()
                .map_err(http_err)?
                .into_reader();
            let cipher = read_capped_blob(reader)?;
            if sha256_hex(&cipher) != hash {
                return Err(AppError::new(ErrorCode::Io, "encrypted blob hash mismatch"));
            }
            let plain = decrypt_blob(&invite.room_key, &cipher)
                .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
            let target = tree::path_of(destination, &rel);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            write_atomic(&target, &plain)?;
        }

        if let Some(comments_b64) = &remote.comments_b64 {
            let plain = decrypt_frame(&invite.room_key, comments_b64)?;
            if let Ok(parsed) = serde_json::from_slice::<CommentsFile>(&plain) {
                write_comments_raw(destination, &sanitize_comments(parsed))?;
            }
        }

        let stored = StoredCollab {
            version: COLLAB_VERSION,
            server_url: invite.server_url,
            room_id: invite.room_id,
            role: invite.role,
            key_b64: encode_b64(&invite.room_key),
            token: invite.token,
            editor_token: None,
            commenter_token: None,
            viewer_token: None,
            doc_state_b64: encode_b64(&doc.encode_state()),
            applied_updates: remote.updates_b64.len(),
        };
        write_collab(destination, &stored)?;
        Ok(dunce::canonicalize(destination)?)
    }

    /// Pulls unseen encrypted updates/comments from `tinteiro-sync`, merges them via `yrs` CRDTs
    /// into the local project, and pushes any permitted local edits/comments.
    pub fn sync(&self, project_id: &str) -> AppResult<ShareStatus> {
        let _sync_guard = lock(&self.sync_lock);
        let session = self.sessions.get(project_id)?;
        let mut stored = read_collab(&session.root)?
            .ok_or_else(|| AppError::new(ErrorCode::NotFound, "project is not shared"))?;
        let room_key = parse_key_32(&stored.key_b64)?;
        let prev_state = decode_b64(&stored.doc_state_b64)
            .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
        let doc = CollabDoc::from_state(&prev_state)
            .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;

        let room_url = format!("{}/v1/rooms/{}", stored.server_url, stored.room_id);

        let prev_doc_files: HashSet<RelPath> = doc
            .text_files()
            .into_keys()
            .chain(doc.binary_files().into_keys())
            .collect();

        // 1. Capture local disk changes relative to our last synced CRDT state if we can edit.
        let mut local_deltas: Vec<Vec<u8>> = Vec::new();
        let mut new_blobs: Vec<(String, Vec<u8>)> = Vec::new();
        if stored.role.can_edit() {
            let prev_texts = doc.text_files();
            let prev_bins = doc.binary_files();
            let entries = tree::list(&session.root)?;
            let current_rels: HashSet<RelPath> = tree::files(&entries).into_iter().collect();

            for rel in &current_rels {
                let full = tree::path_of(&session.root, rel);
                let Ok(meta) = fs::metadata(&full) else {
                    continue;
                };
                if meta.len() > MAX_BINARY_FILE_BYTES {
                    continue;
                }
                let Ok(bytes) = fs::read(&full) else {
                    continue;
                };
                if meta.len() <= MAX_TEXT_FILE_BYTES
                    && let Ok(text) = std::str::from_utf8(&bytes)
                {
                    if prev_texts.get(rel).map(String::as_str) != Some(text)
                        && let Some(upd) = doc.set_text_file(rel, text)
                    {
                        local_deltas.push(upd);
                    }
                } else {
                    // Re-upload binary only if new or missing in manifest.
                    if !prev_bins.contains_key(rel) {
                        let cipher = encrypt_blob(&room_key, &bytes)
                            .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
                        let hash = sha256_hex(&cipher);
                        if let Some(upd) = doc.set_binary_file(rel, &hash) {
                            local_deltas.push(upd);
                        }
                        new_blobs.push((hash, cipher));
                    }
                }
            }

            for old_rel in prev_texts.keys().chain(prev_bins.keys()) {
                if !current_rels.contains(old_rel)
                    && let Some(upd) = doc.remove_file(old_rel)
                {
                    local_deltas.push(upd);
                }
            }
        }

        // 2. Fetch remote room state.
        let remote: RemoteRoomState = http_agent()
            .get(&room_url)
            .set("Authorization", &format!("Bearer {}", stored.token))
            .call()
            .map_err(http_err)?
            .into_json()
            .map_err(std::io::Error::other)?;

        let has_unseen_remote = remote.updates_b64.len() != stored.applied_updates;
        if has_unseen_remote && !local_deltas.is_empty() {
            let _ = self.history.snapshot(project_id, "Before sync");
        }

        let start_idx = if remote.updates_b64.len() < stored.applied_updates {
            if let Some(snap_b64) = &remote.snapshot_b64 {
                let plain = decrypt_frame(&room_key, snap_b64)?;
                doc.apply_update(&plain)
                    .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
            }
            0
        } else {
            stored.applied_updates
        };

        for upd_b64 in &remote.updates_b64[start_idx..] {
            let plain = decrypt_frame(&room_key, upd_b64)?;
            doc.apply_update(&plain)
                .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
        }

        // Materialize merged CRDT state onto local disk.
        let fs_changes = materialize_to_session(
            &session,
            &doc,
            &prev_doc_files,
            &room_url,
            &stored.token,
            &room_key,
        )?;
        if !fs_changes.is_empty() {
            (self.fs_sink)(FsChanged {
                project: project_id.to_owned(),
                changes: fs_changes,
            });
        }

        // Merge comments.
        let local_comments = read_comments_raw(&session.root);
        let merged_comments = if let Some(rem_b64) = &remote.comments_b64 {
            let plain = decrypt_frame(&room_key, rem_b64)?;
            if let Ok(rem_parsed) = serde_json::from_slice::<CommentsFile>(&plain) {
                merge_comments(&local_comments, &sanitize_comments(rem_parsed))
            } else {
                local_comments.clone()
            }
        } else {
            local_comments.clone()
        };
        if merged_comments.comments != local_comments.comments {
            write_comments_raw(&session.root, &merged_comments)?;
        }

        // 3. Upload local blobs, deltas, and comments when permitted by role.
        let mut pushed_updates = 0usize;
        if stored.role.can_edit() {
            for (hash, cipher) in new_blobs {
                let blob_url = format!("{room_url}/blobs/{hash}");
                http_agent()
                    .put(&blob_url)
                    .set("Authorization", &format!("Bearer {}", stored.token))
                    .set("Content-Type", "application/octet-stream")
                    .send_bytes(&cipher)
                    .map_err(http_err)?;
            }
            for delta in &local_deltas {
                let enc = encrypt_blob(&room_key, delta)
                    .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
                http_agent()
                    .post(&format!("{room_url}/updates"))
                    .set("Authorization", &format!("Bearer {}", stored.token))
                    .send_json(AppendUpdateBody {
                        update_b64: encode_b64(&enc),
                    })
                    .map_err(http_err)?;
                pushed_updates += 1;
            }
        }

        if stored.role.can_comment() && !merged_comments.comments.is_empty() {
            let plain = serde_json::to_vec(&merged_comments).map_err(std::io::Error::other)?;
            let enc = encrypt_blob(&room_key, &plain)
                .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
            http_agent()
                .put(&format!("{room_url}/comments"))
                .set("Authorization", &format!("Bearer {}", stored.token))
                .send_json(PutCommentsBody {
                    comments_b64: encode_b64(&enc),
                })
                .map_err(http_err)?;
        }

        stored.doc_state_b64 = encode_b64(&doc.encode_state());
        // Keep `applied_updates` at the remote snapshot length we observed; re-applying our own
        // pushed updates on the next sync is idempotent in `yrs` and prevents skipping concurrent
        // updates pushed by another peer between GET and POST.
        let _ = pushed_updates;
        stored.applied_updates = remote.updates_b64.len();
        write_collab(&session.root, &stored)?;
        status_from_stored(&stored)
    }

    pub fn leave(&self, project_id: &str) -> AppResult<()> {
        self.disconnect_live(project_id);
        let session = self.sessions.get(project_id)?;
        let path = collab_path(&session.root);
        if path.is_file() {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    /// Connects a background WebSocket stream for instant live awareness and update notifications.
    pub fn connect_live(&self, project_id: &str) -> AppResult<()> {
        if lock(&self.live_senders).contains_key(project_id) {
            return Ok(());
        }
        let session = self.sessions.get(project_id)?;
        let Some(stored) = read_collab(&session.root)? else {
            return Ok(());
        };
        let room_key = parse_key_32(&stored.key_b64)?;
        let ws_base = stored
            .server_url
            .replacen("https://", "wss://", 1)
            .replacen("http://", "ws://", 1);
        let ws_url = format!("{ws_base}/v1/rooms/{}/ws", stored.room_id);
        let ws_token = stored.token.clone();

        let (tx, mut rx) = mpsc::unbounded_channel::<String>();
        let sink = self.collab_sink.clone();
        let pid = project_id.to_owned();
        let live_map = self.live_senders.clone();
        let abort = tokio::spawn(async move {
            use tokio_tungstenite::tungstenite::client::IntoClientRequest;
            let Ok(mut req) = ws_url.into_client_request() else {
                lock(&live_map).remove(&pid);
                return;
            };
            if let Ok(val) = format!("Bearer {ws_token}").parse() {
                req.headers_mut().insert("Authorization", val);
            }
            let Ok((stream, _)) = tokio_tungstenite::connect_async(req).await else {
                lock(&live_map).remove(&pid);
                return;
            };
            let (mut ws_tx, mut ws_rx) = stream.split();
            let writer = tokio::spawn(async move {
                while let Some(msg) = rx.recv().await {
                    if ws_tx.send(WsMessage::Text(msg.into())).await.is_err() {
                        break;
                    }
                }
            });

            while let Some(Ok(WsMessage::Text(raw))) = ws_rx.next().await {
                let Ok(frame) = serde_json::from_str::<WsFrame>(&raw) else {
                    continue;
                };
                match frame {
                    WsFrame::Awareness { payload_b64 } => {
                        if let Ok(plain) = decrypt_frame(&room_key, &payload_b64)
                            && let Ok(peer) = serde_json::from_slice::<CollabPeer>(&plain)
                        {
                            sink(CollabEvent::Awareness {
                                project: pid.clone(),
                                peer,
                            });
                        }
                    }
                    WsFrame::Delta { .. } | WsFrame::Comments { .. } => {
                        sink(CollabEvent::RemoteUpdate {
                            project: pid.clone(),
                        });
                    }
                }
            }
            writer.abort();
            lock(&live_map).remove(&pid);
        });
        lock(&self.live_senders).insert(
            project_id.to_owned(),
            LiveConn {
                tx,
                room_key,
                abort,
            },
        );

        Ok(())
    }

    pub fn disconnect_live(&self, project_id: &str) {
        if let Some(conn) = lock(&self.live_senders).remove(project_id) {
            conn.abort.abort();
        }
    }

    pub fn send_awareness(&self, project_id: &str, peer: &CollabPeer) -> AppResult<()> {
        let (tx, room_key) = {
            let map = lock(&self.live_senders);
            let Some(conn) = map.get(project_id) else {
                return Ok(());
            };
            (conn.tx.clone(), conn.room_key)
        };
        let plain = serde_json::to_vec(peer).map_err(std::io::Error::other)?;
        let enc = encrypt_blob(&room_key, &plain)
            .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
        let text = serde_json::to_string(&WsFrame::Awareness {
            payload_b64: encode_b64(&enc),
        })
        .map_err(std::io::Error::other)?;
        let _ = tx.send(text);
        Ok(())
    }
}

fn materialize_to_session(
    session: &Arc<Session>,
    doc: &CollabDoc,
    prev_files: &HashSet<RelPath>,
    room_url: &str,
    token: &str,
    room_key: &[u8; 32],
) -> AppResult<Vec<FsChange>> {
    let mut changes = Vec::new();
    let wanted_texts = doc.text_files();
    let wanted_bins = doc.binary_files();

    // Remove local files that existed in our previous CRDT state and were deleted remotely.
    for rel in prev_files {
        if !wanted_texts.contains_key(rel)
            && !wanted_bins.contains_key(rel)
            && let Ok(target) = session.resolve_existing(rel)
            && target.is_file()
            && fs::remove_file(&target).is_ok()
        {
            changes.push(FsChange {
                rel: rel.clone(),
                kind: ChangeKind::Removed,
            });
        }
    }

    for (rel, content) in &wanted_texts {
        let target = tree::path_of(&session.root, rel);
        let existing = fs::read_to_string(&target).ok();
        if existing.as_deref() != Some(content.as_str()) {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            write_atomic(&target, content.as_bytes())?;
            if let Ok(meta) = fs::metadata(&target) {
                session.note_own_write(rel, Revision::of(&meta));
            }
            changes.push(FsChange {
                rel: rel.clone(),
                kind: ChangeKind::Changed,
            });
        }
    }

    for (rel, hash) in &wanted_bins {
        if !valid_hex_hash(hash) {
            return Err(AppError::new(ErrorCode::InvalidPath, "invalid blob hash"));
        }
        let target = tree::path_of(&session.root, rel);
        if !target.is_file() {
            let blob_url = format!("{room_url}/blobs/{hash}");
            let reader = http_agent()
                .get(&blob_url)
                .set("Authorization", &format!("Bearer {token}"))
                .call()
                .map_err(http_err)?
                .into_reader();
            let cipher = read_capped_blob(reader)?;
            if sha256_hex(&cipher) != *hash {
                return Err(AppError::new(ErrorCode::Io, "encrypted blob hash mismatch"));
            }
            let plain = decrypt_blob(room_key, &cipher)
                .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            write_atomic(&target, &plain)?;
            if let Ok(meta) = fs::metadata(&target) {
                session.note_own_write(rel, Revision::of(&meta));
            }
            changes.push(FsChange {
                rel: rel.clone(),
                kind: ChangeKind::Changed,
            });
        }
    }

    Ok(changes)
}

fn collab_path(root: &Path) -> PathBuf {
    root.join(".tinteiro").join("collab.json")
}

fn read_collab(root: &Path) -> AppResult<Option<StoredCollab>> {
    let path = collab_path(root);
    match fs::read(&path) {
        Ok(bytes) => {
            let parsed: StoredCollab = serde_json::from_slice(&bytes)
                .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
            Ok(Some(parsed))
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}

fn write_collab(root: &Path, stored: &StoredCollab) -> AppResult<()> {
    let path = collab_path(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec_pretty(stored).map_err(std::io::Error::other)?;
    write_atomic(&path, &bytes)?;
    Ok(())
}

fn parse_key_32(key_b64: &str) -> AppResult<[u8; 32]> {
    let vec = decode_b64(key_b64).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    vec.try_into()
        .map_err(|_| AppError::new(ErrorCode::Io, "invalid 32-byte room key"))
}

fn decrypt_frame(room_key: &[u8; 32], b64: &str) -> AppResult<Vec<u8>> {
    let frame = decode_b64(b64).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    decrypt_blob(room_key, &frame).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))
}

fn status_from_stored(stored: &StoredCollab) -> AppResult<ShareStatus> {
    let room_key = parse_key_32(&stored.key_b64)?;
    let make = |role: ShareRole, tok: &Option<String>| -> Option<String> {
        Some(
            InviteLink {
                server_url: stored.server_url.clone(),
                room_id: stored.room_id.clone(),
                role,
                room_key,
                token: tok.as_ref()?.clone(),
            }
            .encode(),
        )
    };
    Ok(ShareStatus {
        server_url: stored.server_url.clone(),
        room_id: stored.room_id.clone(),
        role: stored.role,
        editor_link: make(ShareRole::Editor, &stored.editor_token),
        commenter_link: make(ShareRole::Commenter, &stored.commenter_token),
        viewer_link: make(ShareRole::Viewer, &stored.viewer_token),
    })
}

fn encrypt_local_comments(root: &Path, room_key: &[u8; 32]) -> AppResult<Option<String>> {
    let file = read_comments_raw(root);
    if file.comments.is_empty() {
        return Ok(None);
    }
    let plain = serde_json::to_vec(&file).map_err(std::io::Error::other)?;
    let cipher =
        encrypt_blob(room_key, &plain).map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?;
    Ok(Some(encode_b64(&cipher)))
}

fn read_comments_raw(root: &Path) -> CommentsFile {
    fs::read(root.join(".tinteiro").join("comments.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn write_comments_raw(root: &Path, file: &CommentsFile) -> AppResult<()> {
    let path = root.join(".tinteiro").join("comments.json");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec_pretty(file).map_err(std::io::Error::other)?;
    write_atomic(&path, &bytes)?;
    Ok(())
}

fn sanitize_comments(mut file: CommentsFile) -> CommentsFile {
    file.version = COMMENTS_VERSION;
    file.comments
        .retain(|c| !tinteiro_core::project::is_ignored(&c.rel));
    file
}

fn merge_comments(local: &CommentsFile, remote: &CommentsFile) -> CommentsFile {
    let mut by_id: BTreeMap<String, Comment> = BTreeMap::new();
    for item in &remote.comments {
        by_id.insert(item.id.clone(), item.clone());
    }
    for item in &local.comments {
        by_id
            .entry(item.id.clone())
            .and_modify(|existing| {
                existing.resolved = existing.resolved || item.resolved;
            })
            .or_insert_with(|| item.clone());
    }
    CommentsFile {
        version: COMMENTS_VERSION,
        comments: by_id.into_values().collect(),
    }
}

fn valid_hex_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

fn read_capped_blob(reader: impl Read) -> AppResult<Vec<u8>> {
    let cap = MAX_BINARY_FILE_BYTES + 1024;
    let mut buf = Vec::new();
    reader.take(cap + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > cap {
        return Err(AppError::new(
            ErrorCode::Io,
            "encrypted blob exceeds maximum allowed size",
        ));
    }
    Ok(buf)
}

fn http_err(err: ureq::Error) -> AppError {
    match err {
        ureq::Error::Status(401 | 403, _) => AppError::new(
            ErrorCode::InvalidPath,
            "permission denied for this shared room role",
        ),
        ureq::Error::Status(404, _) => {
            AppError::new(ErrorCode::NotFound, "shared room not found on sync server")
        }
        other => AppError::new(ErrorCode::Io, other.to_string()),
    }
}
