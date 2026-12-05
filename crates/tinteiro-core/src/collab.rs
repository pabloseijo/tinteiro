//! End-to-end encrypted collaboration primitives and `yrs` CRDT project document state.

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use similar::{ChangeTag, TextDiff};
use thiserror::Error;
use ts_rs::TS;
use yrs::updates::decoder::Decode;
use yrs::{
    Any, Doc, GetString, Map, OffsetKind, Options, Out, ReadTxn, StateVector, Text, Transact,
    Update,
};

use crate::paths::RelPath;
use crate::project::is_ignored;

#[derive(Debug, Error)]
pub enum CollabError {
    #[error("invalid invite link")]
    InvalidInvite,
    #[error("decryption failed or data was tampered with")]
    Crypto,
    #[error("invalid CRDT update: {0}")]
    Crdt(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ShareRole {
    Admin,
    Editor,
    Commenter,
    Viewer,
}

impl ShareRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Editor => "editor",
            Self::Commenter => "commenter",
            Self::Viewer => "viewer",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "admin" => Some(Self::Admin),
            "editor" => Some(Self::Editor),
            "commenter" => Some(Self::Commenter),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    pub fn can_admin(self) -> bool {
        matches!(self, Self::Admin)
    }

    pub fn can_edit(self) -> bool {
        matches!(self, Self::Admin | Self::Editor)
    }

    pub fn can_comment(self) -> bool {
        matches!(self, Self::Admin | Self::Editor | Self::Commenter)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InviteLink {
    pub server_url: String,
    pub room_id: String,
    pub role: ShareRole,
    pub room_key: [u8; 32],
    pub token: String,
}

impl InviteLink {
    /// Formats a `tinteiro://join/<server_b64>/<room_id>#<role>:<key_b64>:<token>` invite link.
    /// Everything after `#` stays client-side and is never sent in server URLs.
    pub fn encode(&self) -> String {
        let server_b64 = URL_SAFE_NO_PAD.encode(self.server_url.trim_end_matches('/').as_bytes());
        let key_b64 = URL_SAFE_NO_PAD.encode(self.room_key);
        format!(
            "tinteiro://join/{}/{}#{}:{}:{}",
            server_b64,
            self.room_id,
            self.role.as_str(),
            key_b64,
            self.token
        )
    }

    pub fn decode(raw: &str) -> Result<Self, CollabError> {
        let trimmed = raw.trim();
        let rest = trimmed
            .strip_prefix("tinteiro://join/")
            .ok_or(CollabError::InvalidInvite)?;
        let (path_part, fragment) = rest.split_once('#').ok_or(CollabError::InvalidInvite)?;
        let (server_b64, room_id) = path_part
            .split_once('/')
            .ok_or(CollabError::InvalidInvite)?;
        if room_id.is_empty()
            || !room_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(CollabError::InvalidInvite);
        }
        let server_bytes = URL_SAFE_NO_PAD
            .decode(server_b64)
            .map_err(|_| CollabError::InvalidInvite)?;
        let server_url = String::from_utf8(server_bytes).map_err(|_| CollabError::InvalidInvite)?;
        if !server_url.starts_with("http://") && !server_url.starts_with("https://") {
            return Err(CollabError::InvalidInvite);
        }

        let mut frag_parts = fragment.splitn(3, ':');
        let role_str = frag_parts.next().ok_or(CollabError::InvalidInvite)?;
        let key_b64 = frag_parts.next().ok_or(CollabError::InvalidInvite)?;
        let token = frag_parts.next().ok_or(CollabError::InvalidInvite)?;
        if token.is_empty() {
            return Err(CollabError::InvalidInvite);
        }
        let role = ShareRole::parse(role_str).ok_or(CollabError::InvalidInvite)?;
        let key_vec = URL_SAFE_NO_PAD
            .decode(key_b64)
            .map_err(|_| CollabError::InvalidInvite)?;
        let room_key: [u8; 32] = key_vec.try_into().map_err(|_| CollabError::InvalidInvite)?;

        Ok(Self {
            server_url: server_url.trim_end_matches('/').to_owned(),
            room_id: room_id.to_owned(),
            role,
            room_key,
            token: token.to_owned(),
        })
    }
}

pub fn random_key_32() -> [u8; 32] {
    let mut out = [0u8; 32];
    OsRng.fill_bytes(&mut out);
    out
}

pub fn random_token() -> String {
    let mut bytes = [0u8; 24];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn random_room_id() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

pub fn encrypt_blob(room_key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, CollabError> {
    let cipher = XChaCha20Poly1305::new(Key::from_slice(room_key));
    let mut nonce_bytes = [0u8; 24];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = XNonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|_| CollabError::Crypto)?;
    let mut frame = Vec::with_capacity(24 + ciphertext.len());
    frame.extend_from_slice(&nonce_bytes);
    frame.extend_from_slice(&ciphertext);
    Ok(frame)
}

pub fn decrypt_blob(room_key: &[u8; 32], frame: &[u8]) -> Result<Vec<u8>, CollabError> {
    if frame.len() < 24 + 16 {
        return Err(CollabError::Crypto);
    }
    let cipher = XChaCha20Poly1305::new(Key::from_slice(room_key));
    let nonce = XNonce::from_slice(&frame[..24]);
    cipher
        .decrypt(nonce, &frame[24..])
        .map_err(|_| CollabError::Crypto)
}

pub fn encode_b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn decode_b64(text: &str) -> Result<Vec<u8>, CollabError> {
    URL_SAFE_NO_PAD
        .decode(text.trim())
        .map_err(|_| CollabError::Crypto)
}

const TEXT_MANIFEST: &str = "__tinteiro_text_files";
const BIN_MANIFEST: &str = "__tinteiro_bin_files";

/// A multi-file project backed by a single `yrs::Doc` so concurrent offline and online edits
/// across files merge deterministically without conflicts.
pub struct CollabDoc {
    doc: Doc,
}

impl Default for CollabDoc {
    fn default() -> Self {
        Self::new()
    }
}

impl CollabDoc {
    pub fn new() -> Self {
        let options = Options {
            offset_kind: OffsetKind::Bytes,
            ..Options::default()
        };
        Self {
            doc: Doc::with_options(options),
        }
    }

    pub fn from_state(state_v1: &[u8]) -> Result<Self, CollabError> {
        let this = Self::new();
        if !state_v1.is_empty() {
            this.apply_update(state_v1)?;
        }
        Ok(this)
    }

    pub fn encode_state(&self) -> Vec<u8> {
        let txn = self.doc.transact();
        txn.encode_state_as_update_v1(&StateVector::default())
    }

    pub fn apply_update(&self, update_v1: &[u8]) -> Result<(), CollabError> {
        let update = Update::decode_v1(update_v1).map_err(|e| CollabError::Crdt(e.to_string()))?;
        let mut txn = self.doc.transact_mut();
        txn.apply_update(update)
            .map_err(|e| CollabError::Crdt(e.to_string()))
    }

    /// Updates a text file by applying minimal character-level edits to its `yrs::Text`,
    /// returning the incremental CRDT update bytes if anything changed.
    pub fn set_text_file(&self, rel: &RelPath, new_text: &str) -> Option<Vec<u8>> {
        if is_ignored(rel) {
            return None;
        }
        let before_sv = self.doc.transact().state_vector();
        let text_ref = self.doc.get_or_insert_text(rel.as_str());
        let manifest = self.doc.get_or_insert_map(TEXT_MANIFEST);

        let mut changed = false;
        {
            let mut txn = self.doc.transact_mut();
            let current = text_ref.get_string(&txn);
            let active = manifest.get(&txn, rel.as_str()) == Some(Out::Any(Any::Bool(true)));

            if !active {
                manifest.insert(&mut txn, rel.as_str(), Any::Bool(true));
                changed = true;
            }
            if current != new_text {
                apply_text_diff(&text_ref, &mut txn, &current, new_text);
                changed = true;
            }
        }
        if !changed {
            return None;
        }
        let txn = self.doc.transact();
        Some(txn.encode_state_as_update_v1(&before_sv))
    }

    pub fn set_binary_file(&self, rel: &RelPath, cipher_hash: &str) -> Option<Vec<u8>> {
        if is_ignored(rel) {
            return None;
        }
        let before_sv = self.doc.transact().state_vector();
        let bin_map = self.doc.get_or_insert_map(BIN_MANIFEST);
        let text_map = self.doc.get_or_insert_map(TEXT_MANIFEST);
        {
            let mut txn = self.doc.transact_mut();
            let existing = bin_map.get(&txn, rel.as_str());
            if existing == Some(Out::Any(Any::String(cipher_hash.into()))) {
                return None;
            }
            bin_map.insert(&mut txn, rel.as_str(), Any::String(cipher_hash.into()));
            text_map.insert(&mut txn, rel.as_str(), Any::Bool(false));
        }
        let txn = self.doc.transact();
        Some(txn.encode_state_as_update_v1(&before_sv))
    }

    pub fn remove_file(&self, rel: &RelPath) -> Option<Vec<u8>> {
        let before_sv = self.doc.transact().state_vector();
        let text_map = self.doc.get_or_insert_map(TEXT_MANIFEST);
        let bin_map = self.doc.get_or_insert_map(BIN_MANIFEST);
        let mut changed = false;
        {
            let mut txn = self.doc.transact_mut();
            if text_map.get(&txn, rel.as_str()) == Some(Out::Any(Any::Bool(true))) {
                text_map.insert(&mut txn, rel.as_str(), Any::Bool(false));
                changed = true;
            }
            if bin_map.remove(&mut txn, rel.as_str()).is_some() {
                changed = true;
            }
        }
        if !changed {
            return None;
        }
        let txn = self.doc.transact();
        Some(txn.encode_state_as_update_v1(&before_sv))
    }

    /// Returns all active text files, strictly filtering keys through `RelPath::new` and `!is_ignored`.
    pub fn text_files(&self) -> BTreeMap<RelPath, String> {
        let manifest = self.doc.get_or_insert_map(TEXT_MANIFEST);
        let keys: Vec<RelPath> = {
            let txn = self.doc.transact();
            manifest
                .iter(&txn)
                .filter_map(|(k, v)| {
                    if v != Out::Any(Any::Bool(true)) {
                        return None;
                    }
                    let rel = RelPath::new(k).ok()?;
                    (!is_ignored(&rel)).then_some(rel)
                })
                .collect()
        };
        let mut out = BTreeMap::new();
        for rel in keys {
            let text_ref = self.doc.get_or_insert_text(rel.as_str());
            let txn = self.doc.transact();
            out.insert(rel, text_ref.get_string(&txn));
        }
        out
    }

    /// Returns all active binary asset hashes (`RelPath -> cipher_sha256`), strictly validated.
    pub fn binary_files(&self) -> BTreeMap<RelPath, String> {
        let manifest = self.doc.get_or_insert_map(BIN_MANIFEST);
        let txn = self.doc.transact();
        let mut out = BTreeMap::new();
        for (k, v) in manifest.iter(&txn) {
            let Ok(rel) = RelPath::new(k) else {
                continue;
            };
            if is_ignored(&rel) {
                continue;
            }
            if let Out::Any(Any::String(hash)) = v
                && !hash.is_empty()
            {
                out.insert(rel, hash.to_string());
            }
        }
        out
    }

    /// Test helper injecting a raw untrusted key into the manifest to verify path sanitization.
    #[cfg(test)]
    fn inject_untrusted_key(&self, raw_key: &str) {
        let manifest = self.doc.get_or_insert_map(TEXT_MANIFEST);
        let mut txn = self.doc.transact_mut();
        manifest.insert(&mut txn, raw_key, Any::Bool(true));
    }
}

fn apply_text_diff(
    text_ref: &yrs::TextRef,
    txn: &mut yrs::TransactionMut<'_>,
    old: &str,
    new: &str,
) {
    let diff = TextDiff::from_chars(old, new);
    let mut byte_pos: u32 = 0;
    for op in diff.ops() {
        for change in diff.iter_changes(op) {
            let value = change.value();
            let bytes = value.len() as u32;
            match change.tag() {
                ChangeTag::Equal => {
                    byte_pos += bytes;
                }
                ChangeTag::Delete => {
                    text_ref.remove_range(txn, byte_pos, bytes);
                }
                ChangeTag::Insert => {
                    text_ref.insert(txn, byte_pos, value);
                    byte_pos += bytes;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_and_rejects_tampering_or_wrong_key() {
        let key = random_key_32();
        let wrong = random_key_32();
        let plain = b"\\documentclass{article}\n\\begin{document}Hola\\end{document}";
        let mut frame = encrypt_blob(&key, plain).unwrap();
        assert_ne!(&frame[24..], plain);
        assert_eq!(decrypt_blob(&key, &frame).unwrap(), plain);
        assert!(decrypt_blob(&wrong, &frame).is_err());

        let last = frame.len() - 1;
        frame[last] ^= 0x55;
        assert!(decrypt_blob(&key, &frame).is_err());
    }

    #[test]
    fn invite_links_round_trip_and_validate_scheme() {
        let key = random_key_32();
        let invite = InviteLink {
            server_url: "https://sync.example.org/".into(),
            room_id: "room_abc-123".into(),
            role: ShareRole::Editor,
            room_key: key,
            token: "tok_xyz".into(),
        };
        let encoded = invite.encode();
        assert!(encoded.starts_with("tinteiro://join/"));
        let decoded = InviteLink::decode(&encoded).unwrap();
        assert_eq!(decoded.server_url, "https://sync.example.org");
        assert_eq!(decoded.room_id, "room_abc-123");
        assert_eq!(decoded.role, ShareRole::Editor);
        assert_eq!(decoded.room_key, key);
        assert_eq!(decoded.token, "tok_xyz");

        assert!(InviteLink::decode("https://evil.example/foo").is_err());
    }

    #[test]
    fn concurrent_offline_edits_converge_and_malicious_paths_are_dropped() {
        let rel = RelPath::new("main.tex").unwrap();
        let base = CollabDoc::new();
        base.set_text_file(
            &rel,
            "\\section{Intro}\nFirst paragraph.\n\n\\section{Methods}\nDraft.\n",
        );
        let snapshot = base.encode_state();

        let alice = CollabDoc::from_state(&snapshot).unwrap();
        let bob = CollabDoc::from_state(&snapshot).unwrap();

        let delta_alice = alice
            .set_text_file(
                &rel,
                "\\section{Intro}\nFirst paragraph — edited by Alice.\n\n\\section{Methods}\nDraft.\n",
            )
            .unwrap();
        let delta_bob = bob
            .set_text_file(
                &rel,
                "\\section{Intro}\nFirst paragraph.\n\n\\section{Methods}\nExpanded by Bob with ñ and €.\n",
            )
            .unwrap();

        alice.apply_update(&delta_bob).unwrap();
        bob.apply_update(&delta_alice).unwrap();

        let alice_files = alice.text_files();
        let bob_files = bob.text_files();
        assert_eq!(alice_files, bob_files);
        let merged = alice_files.get(&rel).unwrap();
        assert!(merged.contains("edited by Alice"));
        assert!(merged.contains("Expanded by Bob with ñ and €"));

        // Inject untrusted path traversal and hidden path keys into the CRDT map.
        alice.inject_untrusted_key("../escape.tex");
        alice.inject_untrusted_key(".git/config");
        let sanitized = alice.text_files();
        assert_eq!(sanitized.len(), 1);
        assert!(sanitized.contains_key(&rel));
    }
}
