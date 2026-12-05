//! Serveur MCP Playbench (stdio). Chaque `run_script` lance un processus du jeu
//! (commande : `$PLAYBENCH_GAME`, par défaut `cargo run -q -p dungeon-keys --`).

mod runner;
mod screenshot;
mod snapshot;
mod server;

use rmcp::{ServiceExt, transport::stdio};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let service = server::Playbench::new().serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
