//! Zero-knowledge store-and-forward + live WebSocket room server for Tinteiro.
//!
//! Stores only ciphertext (`XChaCha20-Poly1305` frames) and SHA-256 role-token verifiers.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, Path as AxumPath, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;
use tokio::net::TcpListener;
use tokio::sync::broadcast;

const DEFAULT_MAX_ROOM_BYTES: u64 = 50 * 1024 * 1024;
const MAX_REQUEST_BYTES: usize = 20 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifiedRole {
    Admin,
    Editor,
    Commenter,
    Viewer,
}

impl VerifiedRole {
    fn can_admin(self) -> bool {
        matches!(self, Self::Admin)
    }

    fn can_edit(self) -> bool {
        matches!(self, Self::Admin | Self::Editor)
    }

    fn can_comment(self) -> bool {
        matches!(self, Self::Admin | Self::Editor | Self::Commenter)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomVerifiers {
    pub admin_hash: String,
    pub editor_hash: String,
    pub commenter_hash: String,
    pub viewer_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRoomRequest {
    pub verifiers: RoomVerifiers,
    pub snapshot_b64: String,
    #[serde(default)]
    pub comments_b64: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppendUpdateRequest {
    pub update_b64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PutCommentsRequest {
    pub comments_b64: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EncryptedRoomState {
    pub snapshot_b64: Option<String>,
    pub updates_b64: Vec<String>,
    pub comments_b64: Option<String>,
    pub blobs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WsFrame {
    Delta { payload_b64: String },
    Comments { payload_b64: String },
    Awareness { payload_b64: String },
}

#[derive(Serialize, Deserialize)]
struct RoomDiskMeta {
    version: u32,
    verifiers: RoomVerifiers,
    max_bytes: u64,
}

#[derive(Clone)]
pub struct SyncServerState {
    data_dir: PathBuf,
    max_room_bytes: u64,
    lock: Arc<Mutex<()>>,
    channels: Arc<Mutex<HashMap<String, broadcast::Sender<String>>>>,
}

impl SyncServerState {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            max_room_bytes: DEFAULT_MAX_ROOM_BYTES,
            lock: Arc::new(Mutex::new(())),
            channels: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn room_dir(&self, room_id: &str) -> Result<PathBuf, StatusCode> {
        if room_id.is_empty()
            || room_id.len() > 128
            || !room_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(StatusCode::BAD_REQUEST);
        }
        Ok(self.data_dir.join("rooms").join(room_id))
    }

    fn broadcast_channel(&self, room_id: &str) -> broadcast::Sender<String> {
        let mut map = self.channels.lock().unwrap_or_else(|e| e.into_inner());
        map.entry(room_id.to_owned())
            .or_insert_with(|| broadcast::channel(128).0)
            .clone()
    }
}

pub fn router(state: SyncServerState) -> Router {
    Router::new()
        .route("/v1/rooms/{room_id}", put(put_room).get(get_room))
        .route("/v1/rooms/{room_id}/updates", post(post_update))
        .route("/v1/rooms/{room_id}/comments", put(put_comments))
        .route("/v1/rooms/{room_id}/rotate", post(rotate_tokens))
        .route(
            "/v1/rooms/{room_id}/blobs/{hash}",
            put(put_blob).get(get_blob),
        )
        .route("/v1/rooms/{room_id}/ws", get(ws_room))
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
        .with_state(state)
}

/// Starts an ephemeral server bound to `127.0.0.1:0` and returns its address and shutdown trigger.
pub async fn spawn_ephemeral(
    data_dir: PathBuf,
) -> io::Result<(SocketAddr, tokio::sync::oneshot::Sender<()>)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();
    let app = router(SyncServerState::new(data_dir));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = rx.await;
            })
            .await;
    });
    Ok((addr, tx))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

fn ct_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::trim)
}

fn verify_token(verifiers: &RoomVerifiers, token: &str) -> Option<VerifiedRole> {
    let hash = sha256_hex(token.as_bytes());
    if ct_eq(&hash, &verifiers.admin_hash) {
        Some(VerifiedRole::Admin)
    } else if ct_eq(&hash, &verifiers.editor_hash) {
        Some(VerifiedRole::Editor)
    } else if ct_eq(&hash, &verifiers.commenter_hash) {
        Some(VerifiedRole::Commenter)
    } else if ct_eq(&hash, &verifiers.viewer_hash) {
        Some(VerifiedRole::Viewer)
    } else {
        None
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| io::Error::other("no parent"))?;
    fs::create_dir_all(parent)?;
    let mut tmp = NamedTempFile::new_in(parent)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

fn read_meta(room_dir: &Path) -> Result<RoomDiskMeta, StatusCode> {
    let bytes = fs::read(room_dir.join("meta.json")).map_err(|_| StatusCode::NOT_FOUND)?;
    serde_json::from_slice(&bytes).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn read_state(room_dir: &Path) -> EncryptedRoomState {
    fs::read(room_dir.join("state.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_state(room_dir: &Path, state: &EncryptedRoomState) -> Result<(), StatusCode> {
    let bytes = serde_json::to_vec(state).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    write_atomic(&room_dir.join("state.json"), &bytes)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn dir_size(dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(meta) = fs::metadata(&path) {
            if meta.is_dir() {
                total = total.saturating_add(dir_size(&path));
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

async fn put_room(
    State(server): State<SyncServerState>,
    AxumPath(room_id): AxumPath<String>,
    headers: HeaderMap,
    Json(body): Json<CreateRoomRequest>,
) -> Result<StatusCode, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let room_dir = server.room_dir(&room_id)?;
    let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());

    if room_dir.join("meta.json").is_file() {
        let meta = read_meta(&room_dir)?;
        let role = verify_token(&meta.verifiers, token).ok_or(StatusCode::FORBIDDEN)?;
        if !role.can_edit() {
            return Err(StatusCode::FORBIDDEN);
        }
        let incoming = body.snapshot_b64.len() as u64
            + body.comments_b64.as_ref().map_or(0, |c| c.len() as u64);
        if incoming > meta.max_bytes {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        let mut current = read_state(&room_dir);
        current.snapshot_b64 = Some(body.snapshot_b64);
        current.updates_b64.clear();
        if body.comments_b64.is_some() {
            current.comments_b64 = body.comments_b64;
        }
        save_state(&room_dir, &current)?;
        return Ok(StatusCode::OK);
    }

    // New room creation: caller must present the admin token matching `verifiers.admin_hash`.
    if verify_token(&body.verifiers, token) != Some(VerifiedRole::Admin) {
        return Err(StatusCode::FORBIDDEN);
    }
    let incoming =
        body.snapshot_b64.len() as u64 + body.comments_b64.as_ref().map_or(0, |c| c.len() as u64);
    if incoming > server.max_room_bytes {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let meta = RoomDiskMeta {
        version: 1,
        verifiers: body.verifiers,
        max_bytes: server.max_room_bytes,
    };
    let meta_bytes = serde_json::to_vec(&meta).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    write_atomic(&room_dir.join("meta.json"), &meta_bytes)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let initial = EncryptedRoomState {
        snapshot_b64: Some(body.snapshot_b64),
        updates_b64: Vec::new(),
        comments_b64: body.comments_b64,
        blobs: Vec::new(),
    };
    save_state(&room_dir, &initial)?;
    Ok(StatusCode::CREATED)
}

async fn get_room(
    State(server): State<SyncServerState>,
    AxumPath(room_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<EncryptedRoomState>, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let room_dir = server.room_dir(&room_id)?;
    let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
    let meta = read_meta(&room_dir)?;
    let _role = verify_token(&meta.verifiers, token).ok_or(StatusCode::FORBIDDEN)?;
    Ok(Json(read_state(&room_dir)))
}

async fn post_update(
    State(server): State<SyncServerState>,
    AxumPath(room_id): AxumPath<String>,
    headers: HeaderMap,
    Json(body): Json<AppendUpdateRequest>,
) -> Result<StatusCode, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let room_dir = server.room_dir(&room_id)?;
    {
        let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
        let meta = read_meta(&room_dir)?;
        let role = verify_token(&meta.verifiers, token).ok_or(StatusCode::FORBIDDEN)?;
        if !role.can_edit() {
            return Err(StatusCode::FORBIDDEN);
        }
        if dir_size(&room_dir).saturating_add(body.update_b64.len() as u64) > meta.max_bytes {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        let mut current = read_state(&room_dir);
        current.updates_b64.push(body.update_b64.clone());
        save_state(&room_dir, &current)?;
    }
    if let Ok(text) = serde_json::to_string(&WsFrame::Delta {
        payload_b64: body.update_b64,
    }) {
        let _ = server.broadcast_channel(&room_id).send(text);
    }
    Ok(StatusCode::OK)
}

async fn put_comments(
    State(server): State<SyncServerState>,
    AxumPath(room_id): AxumPath<String>,
    headers: HeaderMap,
    Json(body): Json<PutCommentsRequest>,
) -> Result<StatusCode, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let room_dir = server.room_dir(&room_id)?;
    {
        let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
        let meta = read_meta(&room_dir)?;
        let role = verify_token(&meta.verifiers, token).ok_or(StatusCode::FORBIDDEN)?;
        if !role.can_comment() {
            return Err(StatusCode::FORBIDDEN);
        }
        if dir_size(&room_dir).saturating_add(body.comments_b64.len() as u64) > meta.max_bytes {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        let mut current = read_state(&room_dir);
        current.comments_b64 = Some(body.comments_b64.clone());
        save_state(&room_dir, &current)?;
    }
    if let Ok(text) = serde_json::to_string(&WsFrame::Comments {
        payload_b64: body.comments_b64,
    }) {
        let _ = server.broadcast_channel(&room_id).send(text);
    }
    Ok(StatusCode::OK)
}

async fn rotate_tokens(
    State(server): State<SyncServerState>,
    AxumPath(room_id): AxumPath<String>,
    headers: HeaderMap,
    Json(verifiers): Json<RoomVerifiers>,
) -> Result<StatusCode, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let room_dir = server.room_dir(&room_id)?;
    let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut meta = read_meta(&room_dir)?;
    let role = verify_token(&meta.verifiers, token).ok_or(StatusCode::FORBIDDEN)?;
    if !role.can_admin() {
        return Err(StatusCode::FORBIDDEN);
    }
    meta.verifiers = verifiers;
    let bytes = serde_json::to_vec(&meta).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    write_atomic(&room_dir.join("meta.json"), &bytes)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::OK)
}

async fn put_blob(
    State(server): State<SyncServerState>,
    AxumPath((room_id, hash)): AxumPath<(String, String)>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Result<StatusCode, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(StatusCode::BAD_REQUEST);
    }
    if !ct_eq(&sha256_hex(&bytes), &hash.to_ascii_lowercase()) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let room_dir = server.room_dir(&room_id)?;
    let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
    let meta = read_meta(&room_dir)?;
    let role = verify_token(&meta.verifiers, token).ok_or(StatusCode::FORBIDDEN)?;
    if !role.can_edit() {
        return Err(StatusCode::FORBIDDEN);
    }
    if dir_size(&room_dir).saturating_add(bytes.len() as u64) > meta.max_bytes {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let lower = hash.to_ascii_lowercase();
    let blob_path = room_dir.join("blobs").join(format!("{lower}.bin"));
    if !blob_path.is_file() {
        write_atomic(&blob_path, &bytes).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    let mut current = read_state(&room_dir);
    if !current.blobs.contains(&lower) {
        current.blobs.push(lower);
        save_state(&room_dir, &current)?;
    }
    Ok(StatusCode::OK)
}

async fn get_blob(
    State(server): State<SyncServerState>,
    AxumPath((room_id, hash)): AxumPath<(String, String)>,
    headers: HeaderMap,
) -> Result<Bytes, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let room_dir = server.room_dir(&room_id)?;
    let meta = {
        let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
        read_meta(&room_dir)?
    };
    let _role = verify_token(&meta.verifiers, token).ok_or(StatusCode::FORBIDDEN)?;
    let blob_path = room_dir
        .join("blobs")
        .join(format!("{}.bin", hash.to_ascii_lowercase()));
    let data = fs::read(blob_path).map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Bytes::from(data))
}

#[derive(Deserialize)]
struct WsQuery {
    #[serde(default)]
    token: Option<String>,
}

async fn ws_room(
    State(server): State<SyncServerState>,
    AxumPath(room_id): AxumPath<String>,
    headers: HeaderMap,
    Query(query): Query<WsQuery>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, StatusCode> {
    let token = bearer_token(&headers)
        .map(str::to_owned)
        .or(query.token)
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let room_dir = server.room_dir(&room_id)?;
    let role = {
        let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
        let meta = read_meta(&room_dir)?;
        verify_token(&meta.verifiers, &token).ok_or(StatusCode::FORBIDDEN)?
    };
    Ok(ws.on_upgrade(move |socket| handle_ws(socket, server, room_id, room_dir, token, role)))
}

async fn handle_ws(
    socket: WebSocket,
    server: SyncServerState,
    room_id: String,
    room_dir: PathBuf,
    token: String,
    role: VerifiedRole,
) {
    let tx = server.broadcast_channel(&room_id);
    let mut rx = tx.subscribe();
    let (mut ws_tx, mut ws_rx) = socket.split();

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if ws_tx.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = ws_rx.next().await {
        let Message::Text(text) = msg else {
            continue;
        };
        let Ok(frame) = serde_json::from_str::<WsFrame>(&text) else {
            continue;
        };
        match &frame {
            WsFrame::Delta { payload_b64 } => {
                if !role.can_edit() {
                    continue;
                }
                let ok = {
                    let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
                    if let Ok(meta) = read_meta(&room_dir) {
                        if verify_token(&meta.verifiers, &token).is_none() {
                            break;
                        }
                        if dir_size(&room_dir).saturating_add(payload_b64.len() as u64)
                            <= meta.max_bytes
                        {
                            let mut current = read_state(&room_dir);
                            current.updates_b64.push(payload_b64.clone());
                            save_state(&room_dir, &current).is_ok()
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                };
                if !ok {
                    continue;
                }
            }
            WsFrame::Comments { payload_b64 } => {
                if !role.can_comment() {
                    continue;
                }
                let ok = {
                    let _guard = server.lock.lock().unwrap_or_else(|e| e.into_inner());
                    if let Ok(meta) = read_meta(&room_dir) {
                        if verify_token(&meta.verifiers, &token).is_none() {
                            break;
                        }
                        if dir_size(&room_dir).saturating_add(payload_b64.len() as u64)
                            <= meta.max_bytes
                        {
                            let mut current = read_state(&room_dir);
                            current.comments_b64 = Some(payload_b64.clone());
                            save_state(&room_dir, &current).is_ok()
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                };
                if !ok {
                    continue;
                }
            }
            WsFrame::Awareness { .. } => {}
        }
        let _ = tx.send(text.to_string());
    }

    send_task.abort();
    let _ = send_task.await;
    if tx.receiver_count() == 0 {
        let mut map = server.channels.lock().unwrap_or_else(|e| e.into_inner());
        if map.get(&room_id).is_some_and(|ch| ch.receiver_count() == 0) {
            map.remove(&room_id);
        }
    }
}
