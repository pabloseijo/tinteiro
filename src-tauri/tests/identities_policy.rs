use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use tinteiro_app::services::identity::{
    IdentityService, escape_latex_text, load_institution_policy,
};
use tinteiro_app::services::templates::TemplateService;
use tinteiro_app::state::{AppDirs, AppState};
use tinteiro_core::paths::RelPath;

fn make_state(base: &std::path::Path) -> AppState {
    let dirs = AppDirs {
        config: base.join("config"),
        data: base.join("data"),
        cache: base.join("cache"),
        dictionaries: base.join("dicts"),
    };
    AppState::new(&dirs, Arc::new(|_| {}), Arc::new(|_| {}))
}

#[test]
fn per_project_identities_persist_isolate_and_clear() {
    let dir = tempfile::tempdir().unwrap();
    let cookie_path = dir.path().join("project-identities.json");

    {
        let service = IdentityService::load(cookie_path.clone());
        assert!(service.get("room-alpha").identity.is_none());

        let alice = service.set("room-alpha", "Alice").unwrap();
        assert_eq!(alice.display_name, "Alice");
        assert!(alice.peer_id.starts_with("peer-"));

        // Different project is isolated, while last_display_name suggests "Alice".
        let lookup_beta = service.get("room-beta");
        assert!(lookup_beta.identity.is_none());
        assert_eq!(lookup_beta.last_display_name.as_deref(), Some("Alice"));

        let bob = service.set("room-beta", "Bob & Co_1").unwrap();
        assert_ne!(bob.peer_id, alice.peer_id);

        // Updating name on the same project keeps the same peer_id and color.
        let alice_renamed = service.set("room-alpha", "Alice M.").unwrap();
        assert_eq!(alice_renamed.peer_id, alice.peer_id);
        assert_eq!(alice_renamed.color, alice.color);
        assert_eq!(alice_renamed.display_name, "Alice M.");
    }

    // Reopen from disk: cookies persist across restarts.
    let reopened = IdentityService::load(cookie_path);
    assert_eq!(
        reopened
            .get("room-alpha")
            .identity
            .as_ref()
            .map(|i| i.display_name.as_str()),
        Some("Alice M.")
    );
    assert_eq!(
        reopened
            .get("room-beta")
            .identity
            .as_ref()
            .map(|i| i.display_name.as_str()),
        Some("Bob & Co_1")
    );

    // One-click clear removes all cookies and last_display_name.
    reopened.clear(None).unwrap();
    assert!(reopened.get("room-alpha").identity.is_none());
    assert!(reopened.get("room-beta").identity.is_none());
    assert!(reopened.last_display_name().is_none());
}

#[test]
fn comments_carry_author_and_templates_escape_latex_author() {
    let dir = tempfile::tempdir().unwrap();
    let state = make_state(dir.path());
    let project_dir = dir.path().join("paper");

    let author_name = "María & O'Connor_#1";
    state
        .templates
        .populate_with_author("article", &project_dir, Some(author_name))
        .unwrap();
    let main_tex = fs::read_to_string(project_dir.join("main.tex")).unwrap();
    assert!(
        main_tex.contains(&format!("\\author{{{}}}", escape_latex_text(author_name))),
        "expected escaped author in main.tex, got:\n{main_tex}"
    );

    let snap = state.projects.open(project_dir.to_str().unwrap()).unwrap();
    let comment = state
        .comments
        .add(
            &snap.id,
            &RelPath::new("main.tex").unwrap(),
            1,
            "Check notation",
            Some("Pablo".to_owned()),
        )
        .unwrap();
    assert_eq!(comment.author.as_deref(), Some("Pablo"));

    let listed = state.comments.list(&snap.id).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].author.as_deref(), Some("Pablo"));
}

#[test]
fn institutional_policy_loads_defaults_and_extra_templates() {
    let dir = tempfile::tempdir().unwrap();
    let extra_tpl_root = dir.path().join("uni-templates");
    let lab_tpl = extra_tpl_root.join("uvigo-tfg");
    fs::create_dir_all(&lab_tpl).unwrap();
    fs::write(
        lab_tpl.join("main.tex"),
        "\\documentclass{report}\n\\begin{document}\nUVigo\n\\end{document}\n",
    )
    .unwrap();

    let policy_path = dir.path().join("policy.json");
    let policy_json = serde_json::json!({
        "organization_name": "Universidade de Vigo",
        "sync_server_url": "https://sync.uvigo.example",
        "default_locale": "gl",
        "default_engine": "tectonic",
        "extra_template_dirs": [extra_tpl_root.to_string_lossy()]
    });
    fs::write(
        &policy_path,
        serde_json::to_vec_pretty(&policy_json).unwrap(),
    )
    .unwrap();

    let policy = load_institution_policy(Some(&policy_path)).expect("policy should load");
    assert_eq!(
        policy.organization_name.as_deref(),
        Some("Universidade de Vigo")
    );
    assert_eq!(
        policy.sync_server_url.as_deref(),
        Some("https://sync.uvigo.example")
    );
    assert_eq!(policy.default_locale.as_deref(), Some("gl"));

    let templates = TemplateService::with_extra_dirs(
        dir.path().join("user-templates"),
        policy
            .extra_template_dirs
            .iter()
            .map(PathBuf::from)
            .collect(),
    );
    let listed = templates.list();
    let found = listed
        .iter()
        .find(|t| t.name == "uvigo-tfg")
        .expect("institutional template should be listed");
    assert!(found.id.starts_with("policy:0:"));

    let dest = dir.path().join("student-tfg");
    templates.populate(&found.id, &dest).unwrap();
    assert!(
        fs::read_to_string(dest.join("main.tex"))
            .unwrap()
            .contains("UVigo")
    );
}
