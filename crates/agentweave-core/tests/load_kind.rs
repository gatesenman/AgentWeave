use agentweave_core::config::AgentWeaveConfig;
use std::fs;
use tempfile::tempdir;

fn write_main(dir: &std::path::Path, body: &str) {
    let cfg = dir.join(".agentweave");
    fs::create_dir_all(&cfg).unwrap();
    fs::write(cfg.join("agentweave.yaml"), body).unwrap();
}

fn minimal(name: &str, kind: &str, ver: &str) -> String {
    format!(
        "apiVersion: {ver}\nkind: {kind}\nmetadata:\n  name: {name}\n"
    )
}

#[test]
fn load_rejects_wrong_kind() {
    let dir = tempdir().unwrap();
    write_main(dir.path(), &minimal("demo", "Fragment", "agentweave/v1"));
    let err = AgentWeaveConfig::load(dir.path()).unwrap_err().to_string();
    assert!(err.contains("kind") && err.contains("Project"), "{err}");
}

#[test]
fn load_rejects_empty_name_and_unknown_api_version() {
    let dir = tempdir().unwrap();
    write_main(dir.path(), &minimal("\"\"", "Project", "agentweave/v1"));
    // YAML name: "" 
    write_main(
        dir.path(),
        "apiVersion: agentweave/v1\nkind: Project\nmetadata:\n  name: \"\"\n",
    );
    let err = AgentWeaveConfig::load(dir.path()).unwrap_err().to_string();
    assert!(err.to_lowercase().contains("name"), "{err}");

    write_main(dir.path(), &minimal("demo", "Project", "agentweave/v9"));
    let err = AgentWeaveConfig::load(dir.path()).unwrap_err().to_string();
    assert!(err.to_lowercase().contains("apiversion") || err.contains("apiVersion") || err.contains("unsupported"), "{err}");
}

#[test]
fn load_accepts_v1_project() {
    let dir = tempdir().unwrap();
    write_main(dir.path(), &minimal("demo", "Project", "agentweave/v1"));
    let cfg = AgentWeaveConfig::load(dir.path()).unwrap();
    assert_eq!(cfg.metadata.name, "demo");
}

