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
fn load_skills_from_yml_and_rejects_duplicate_agent_names() {
    let dir = tempdir().unwrap();
    write_main(dir.path(), &minimal("demo", "Project", "agentweave/v1"));
    let skills = dir.path().join(".agentweave/skills/translator");
    fs::create_dir_all(&skills).unwrap();
    fs::write(
        skills.join("skill.yml"),
        "name: translator\ndescription: t\n",
    )
    .unwrap();
    let cfg = AgentWeaveConfig::load(dir.path()).unwrap();
    assert_eq!(cfg.skills.len(), 1);
    assert_eq!(cfg.skills[0].name, "translator");

    let agents = dir.path().join(".agentweave/agents");
    fs::create_dir_all(&agents).unwrap();
    fs::write(agents.join("a.yaml"), "name: coder\n").unwrap();
    fs::write(agents.join("b.yaml"), "name: coder\n").unwrap();
    let err = AgentWeaveConfig::load(dir.path()).unwrap_err().to_string();
    assert!(err.to_lowercase().contains("duplicate"), "{err}");
}

