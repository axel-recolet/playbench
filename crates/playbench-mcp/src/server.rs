//! Outils MCP : `run_script`, `snapshot`, `screenshot` et `get_api_docs`.

use crate::{runner, screenshot, snapshot};
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig};
use rmcp::{ErrorData, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;

/// Documentation de l'API Rhai, embarquée à la compilation.
pub const API_DOCS: &str = include_str!("../../../docs/api.md");

/// Méthode de chasse aux bugs, envoyée comme instructions du serveur.
pub const METHOD: &str = include_str!("../../../docs/methode.md");

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RunScriptArgs {
    /// Code du scénario Rhai (voir get_api_docs).
    pub code: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SnapshotArgs {
    /// Script Rhai exécuté avant la capture (optionnel).
    pub setup: Option<String>,
}

#[derive(Clone)]
pub struct Playbench {
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Playbench {
    pub fn new() -> Self {
        Self { tool_router: Self::tool_router() }
    }

    #[tool(description = "Exécute un scénario Rhai de façon déterministe dans le jeu \
        et renvoie le rapport JSON (passed, frames, assertions, events). \
        Lire get_api_docs avant d'écrire un scénario.")]
    async fn run_script(
        &self,
        Parameters(args): Parameters<RunScriptArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        match runner::run(&args.code).await {
            Ok(text) => Ok(CallToolResult::success(vec![ContentBlock::text(text)])),
            Err(e) => Ok(CallToolResult::error(vec![ContentBlock::text(e.to_string())])),
        }
    }

    #[tool(description = "Renvoie l'état sémantique du jeu (une ligne par entité \
        nommée observable), après un script de mise en place optionnel \
        (ex. spawn_player(\"room1/start\"); step(30)). En cas d'échec, renvoie le rapport.")]
    async fn snapshot(
        &self,
        Parameters(args): Parameters<SnapshotArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        match runner::run(&snapshot::script(args.setup.as_deref())).await {
            Ok(text) => {
                let out = snapshot::extract(&text).unwrap_or(text);
                Ok(CallToolResult::success(vec![ContentBlock::text(out)]))
            }
            Err(e) => Ok(CallToolResult::error(vec![ContentBlock::text(e.to_string())])),
        }
    }

    #[tool(description = "Capture d'écran PNG (1280x720) du jeu après un script de         mise en place optionnel (ex. spawn_player(\"room1/start\"); step(30)).         Nécessite un GPU. En cas d'échec, renvoie le rapport.")]
    async fn screenshot(
        &self,
        Parameters(args): Parameters<SnapshotArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let setup = args.setup.as_deref();
        let make = |dir: &std::path::Path| {
            screenshot::script(setup, &dir.join(screenshot::FILE).to_string_lossy())
        };
        match runner::run_capture(make, true).await {
            Ok((_, Some(png))) => {
                use base64::Engine;
                let data = base64::engine::general_purpose::STANDARD.encode(png);
                Ok(CallToolResult::success(vec![ContentBlock::image(data, "image/png")]))
            }
            Ok((text, None)) => Ok(CallToolResult::error(vec![ContentBlock::text(text)])),
            Err(e) => Ok(CallToolResult::error(vec![ContentBlock::text(e.to_string())])),
        }
    }

    #[tool(description = "Renvoie la documentation de l'API de scénario Rhai.")]
    async fn get_api_docs(&self) -> Result<CallToolResult, ErrorData> {
        Ok(CallToolResult::success(vec![ContentBlock::text(format!("{METHOD}\n{API_DOCS}"))]))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Playbench {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(METHOD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_instructions_portent_la_methode() {
        let info = Playbench::new().get_info();
        assert!(info.instructions.unwrap().contains("Contournement de prérequis"));
    }
}
