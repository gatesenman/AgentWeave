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
fn load_mcp_servers_from_mapping() {
    let dir = tempdir().unwrap();
    write_main(dir.path(), &minimal("demo", "Project", "agentweave/v1"));
    let mcp = dir.path().join(".agentweave/mcp");
    fs::create_dir_all(&mcp).unwrap();
    fs::write(
        mcp.join("servers.yaml"),
        "servers:\n  - name: docs\n    command: npx\n    args: [\"-y\", \"@modelcontextprotocol/server-filesystem\"]\n",
    )
    .unwrap();
    let cfg = AgentWeaveConfig::load(dir.path()).unwrap();
    assert_eq!(cfg.mcp_servers.len(), 1);
    assert_eq!(cfg.mcp_servers[0].name, "docs");
}
