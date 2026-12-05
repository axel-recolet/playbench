//! Serveur MCP Playbench (stdio).
//!
//! Outils prévus :
//! - run_script(code)  -> exécute un scénario Rhai, renvoie le rapport JSON
//! - get_api_docs()    -> renvoie docs/api.md
//! - snapshot()        -> état sémantique courant
//! - screenshot()      -> capture ponctuelle

fn main() -> anyhow::Result<()> {
    // TODO étape 5 : boucle JSON-RPC stdio + connexion au jeu (socket local).
    eprintln!("playbench-mcp : pas encore implémenté");
    Ok(())
}
