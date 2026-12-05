use std::fs;
use std::sync::Arc;

use tinteiro_app::state::{AppDirs, AppState};

fn make_device_state(base: &std::path::Path) -> AppState {
    let dirs = AppDirs {
        config: base.join("config"),
        data: base.join("data"),
        cache: base.join("cache"),
        dictionaries: base.join("dicts"),
    };
    AppState::new(&dirs, Arc::new(|_| {}), Arc::new(|_| {}))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cloud_vault_syncs_projects_across_two_computers_with_zero_plaintext_on_server() {
    let server_dir = tempfile::tempdir().unwrap();
    let (addr, shutdown) = tinteiro_sync::spawn_ephemeral(server_dir.path().to_path_buf())
        .await
        .unwrap();
    let server_url = format!("http://{addr}");

    let pc1_home = tempfile::tempdir().unwrap();
    let pc2_home = tempfile::tempdir().unwrap();
    let pc1 = make_device_state(pc1_home.path());
    let pc2 = make_device_state(pc2_home.path());

    // PC 1 creates a local LaTeX project.
    let pc1_proj = pc1_home.path().join("tesis-uvigo");
    fs::create_dir_all(&pc1_proj).unwrap();
    fs::write(
        pc1_proj.join("main.tex"),
        "\\documentclass{article}\n\\begin{document}\nSecret thesis content\n\\end{document}\n",
    )
    .unwrap();

    // PC 1 activates personal cloud vault and publishes its project.
    let vault1 = tokio::task::block_in_place(|| pc1.vault.create(&server_url, None)).unwrap();
    assert!(vault1.sync_link.starts_with("tinteiro://vault/"));
    let published =
        tokio::task::block_in_place(|| pc1.vault.publish_project(pc1_proj.to_str().unwrap()))
            .unwrap();
    assert_eq!(published.projects.len(), 1);
    assert_eq!(published.projects[0].name, "tesis-uvigo");
    assert!(published.projects[0].local_path.is_some());

    // PC 2 pairs using ONLY the sync_link (zero account/email/password) and sees PC 1's project.
    let vault2 =
        tokio::task::block_in_place(|| pc2.vault.connect(&vault1.sync_link, None)).unwrap();
    assert_eq!(vault2.projects.len(), 1);
    assert_eq!(vault2.projects[0].name, "tesis-uvigo");
    assert!(vault2.projects[0].local_path.is_none());

    // PC 2 pulls the project with one click and verifies exact content.
    let room_id = vault2.projects[0].room_id.clone();
    let pulled_path = tokio::task::block_in_place(|| pc2.vault.pull_project(&room_id)).unwrap();
    let pulled_tex = fs::read_to_string(pulled_path.join("main.tex")).unwrap();
    assert!(pulled_tex.contains("Secret thesis content"));

    // Verify server disk contains zero plaintext project names or LaTeX text.
    let mut server_blob = String::new();
    collect_files(server_dir.path(), &mut server_blob);
    assert!(!server_blob.contains("tesis-uvigo"));
    assert!(!server_blob.contains("Secret thesis content"));

    let _ = shutdown.send(());
}

fn collect_files(dir: &std::path::Path, out: &mut String) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_files(&p, out);
            } else if let Ok(bytes) = fs::read(&p) {
                out.push_str(&String::from_utf8_lossy(&bytes));
            }
        }
    }
}
