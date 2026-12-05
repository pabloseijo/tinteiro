use std::fs;
use std::path::Path;
use std::sync::Arc;

use tempfile::tempdir;
use tinteiro_app::state::{AppDirs, AppState};
use tinteiro_core::paths::RelPath;

fn make_state(base: &Path) -> AppState {
    let dirs = AppDirs {
        config: base.join("config"),
        data: base.join("data"),
        cache: base.join("cache"),
        dictionaries: base.join("dictionaries"),
    };
    AppState::new(&dirs, Arc::new(|_| {}), Arc::new(|_| {}))
}

fn collect_all_server_bytes(dir: &Path, out: &mut Vec<u8>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_all_server_bytes(&p, out);
        } else if let Ok(bytes) = fs::read(&p) {
            out.extend_from_slice(&bytes);
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn offline_and_concurrent_e2ee_sync_works_without_host_online_and_enforces_roles() {
    let tmp = tempdir().unwrap();
    let server_dir = tmp.path().join("sync-server");
    let (addr, shutdown) = tinteiro_sync::spawn_ephemeral(server_dir.clone())
        .await
        .unwrap();
    let server_url = format!("http://{addr}");

    // 1. Alice creates a multi-file project (text + binary PNG) and shares it.
    let alice_state = make_state(&tmp.path().join("alice-app"));
    let alice_proj = tmp.path().join("alice-paper");
    fs::create_dir_all(alice_proj.join("figs")).unwrap();
    fs::write(
        alice_proj.join("main.tex"),
        "\\documentclass{article}\n\\begin{document}\nIntro line.\n\nMethods line.\n\\end{document}\n",
    )
    .unwrap();
    let png_bytes: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
    fs::write(alice_proj.join("figs").join("plot.png"), png_bytes).unwrap();

    let alice_snap = alice_state
        .projects
        .open(alice_proj.to_str().unwrap())
        .unwrap();
    let share_status =
        tokio::task::block_in_place(|| alice_state.share.create(&alice_snap.id, &server_url))
            .unwrap();
    let editor_link = share_status.editor_link.clone().unwrap();
    let viewer_link = share_status.viewer_link.clone().unwrap();

    // Alice closes her project / goes completely offline!
    alice_state.projects.close(&alice_snap.id);

    // Verify zero plaintext LaTeX or filenames appear anywhere on the server's disk.
    let mut raw_server = Vec::new();
    collect_all_server_bytes(&server_dir, &mut raw_server);
    let raw_server_lossy = String::from_utf8_lossy(&raw_server);
    assert!(!raw_server_lossy.contains("documentclass"));
    assert!(!raw_server_lossy.contains("Methods line"));
    assert!(!raw_server_lossy.contains("plot.png"));

    // 2. While Alice is offline, Bob joins via the Editor invite link, gets text + binary,
    //    edits main.tex, adds an anchored comment, syncs, and goes offline!
    let bob_state = make_state(&tmp.path().join("bob-app"));
    let bob_dest = tmp.path().join("bob-copy");
    let bob_root =
        tokio::task::block_in_place(|| bob_state.share.join_into(&editor_link, &bob_dest)).unwrap();
    let bob_snap = bob_state.projects.open(bob_root.to_str().unwrap()).unwrap();
    bob_state
        .projects
        .set_origin(&bob_snap.root, Some("shared".into()))
        .unwrap();

    assert_eq!(
        fs::read(bob_dest.join("figs").join("plot.png")).unwrap(),
        png_bytes
    );

    fs::write(
        bob_dest.join("main.tex"),
        "\\documentclass{article}\n\\begin{document}\nIntro line.\n\nMethods line — updated by Bob offline!\n\\end{document}\n",
    )
    .unwrap();
    let main_rel = RelPath::new("main.tex").unwrap();
    bob_state
        .comments
        .add(
            &bob_snap.id,
            &main_rel,
            5,
            "Please check this method",
            Some("Bob".to_owned()),
        )
        .unwrap();

    tokio::task::block_in_place(|| bob_state.share.sync(&bob_snap.id)).unwrap();
    bob_state.projects.close(&bob_snap.id);

    // 3. While Bob is offline, Alice reopens her project (having also edited Intro offline!)
    //    and syncs: both offline edits merge cleanly via yrs CRDTs AND Bob's comment arrives!
    fs::write(
        alice_proj.join("main.tex"),
        "\\documentclass{article}\n\\begin{document}\nIntro line — refined by Alice!\n\nMethods line.\n\\end{document}\n",
    )
    .unwrap();
    let alice_reopened = alice_state
        .projects
        .open(alice_proj.to_str().unwrap())
        .unwrap();
    tokio::task::block_in_place(|| alice_state.share.sync(&alice_reopened.id)).unwrap();

    let alice_merged = fs::read_to_string(alice_proj.join("main.tex")).unwrap();
    assert!(alice_merged.contains("refined by Alice!"));
    assert!(alice_merged.contains("updated by Bob offline!"));

    let alice_comments = alice_state.comments.list(&alice_reopened.id).unwrap();
    assert_eq!(alice_comments.len(), 1);
    assert_eq!(alice_comments[0].body, "Please check this method");

    // 4. Role enforcement: a Viewer can join and read, and server rejects forged Viewer writes.
    let carol_state = make_state(&tmp.path().join("carol-app"));
    let carol_dest = tmp.path().join("carol-viewer");
    tokio::task::block_in_place(|| carol_state.share.join_into(&viewer_link, &carol_dest)).unwrap();
    let carol_tex = fs::read_to_string(carol_dest.join("main.tex")).unwrap();
    assert!(carol_tex.contains("refined by Alice!"));
    assert!(carol_tex.contains("updated by Bob offline!"));

    let parsed_viewer = tinteiro_core::collab::InviteLink::decode(&viewer_link).unwrap();
    let forbidden = tokio::task::block_in_place(|| {
        matches!(
            ureq::post(&format!(
                "{}/v1/rooms/{}/updates",
                parsed_viewer.server_url, parsed_viewer.room_id
            ))
            .set("Authorization", &format!("Bearer {}", parsed_viewer.token))
            .send_json(serde_json::json!({ "update_b64": "AAAA" })),
            Err(ureq::Error::Status(403, _))
        )
    });
    assert!(forbidden);

    let _ = shutdown.send(());
}
