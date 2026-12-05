//! Bout en bout : le serveur MCP, piloté sur stdio, exécute 01_jump.rhai
//! sur le vrai jeu.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Compile le jeu et renvoie le chemin de son binaire.
fn game_binary() -> PathBuf {
    let ok = Command::new("cargo")
        .args(["build", "-q", "-p", "dungeon-keys"])
        .current_dir(root())
        .status()
        .unwrap()
        .success();
    assert!(ok, "compilation du jeu");
    root().join("target/debug").join(format!("dungeon-keys{}", std::env::consts::EXE_SUFFIX))
}

/// Envoie des messages JSON-RPC et renvoie les réponses (celles qui ont un id).
fn exchange(messages: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_playbench-mcp"))
        .env("PLAYBENCH_GAME", game_binary())
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut responses = vec![];
    for m in messages {
        writeln!(stdin, "{m}").unwrap();
        if m.get("id").is_some() {
            let line = out.next().unwrap().unwrap();
            responses.push(serde_json::from_str(&line).unwrap());
        }
    }
    drop(stdin);
    child.wait().unwrap();
    responses
}

fn request(id: u32, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

#[test]
fn run_script_execute_le_scenario_via_mcp() {
    let code = std::fs::read_to_string(root().join("scenarios/01_jump.rhai")).unwrap();
    let init = json!({"protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": {"name": "test", "version": "0"}});
    let r = exchange(&[
        request(1, "initialize", init),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        request(2, "tools/list", json!({})),
        request(3, "tools/call", json!({"name": "run_script", "arguments": {"code": code}})),
        request(4, "tools/call", json!({"name": "get_api_docs", "arguments": {}})),
    ]);
    let tools: Vec<&str> =
        r[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert!(tools.contains(&"run_script") && tools.contains(&"get_api_docs"), "{tools:?}");
    let report: Value = serde_json::from_str(r[2]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(report["passed"], true, "{report}");
    assert_eq!(report["frames"], 91);
    assert!(r[3]["result"]["content"][0]["text"].as_str().unwrap().contains("spawn_player"));
}
