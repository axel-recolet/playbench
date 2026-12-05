//! Exécute un scénario : un processus du jeu par script, sans état partagé.

/// Commande qui lance le jeu ; `--playbench <script>` est ajouté à la fin.
#[derive(Debug, PartialEq)]
pub struct GameCommand {
    pub program: String,
    pub args: Vec<String>,
}

pub const DEFAULT_GAME: &str = "cargo run -q -p dungeon-keys --";

/// Lit la commande depuis `$PLAYBENCH_GAME` (mots séparés par des espaces).
pub fn parse_command(env: Option<String>) -> GameCommand {
    let line = env.unwrap_or_else(|| DEFAULT_GAME.into());
    let mut words = line.split_whitespace().map(String::from);
    let program = words.next().unwrap_or_default();
    GameCommand { program, args: words.collect() }
}

/// Texte renvoyé à l'agent : le rapport JSON, ou la fin de stderr si le jeu
/// n'a pas produit de rapport (crash, erreur de compilation…).
pub fn format_result(report: Option<String>, stderr: &str) -> String {
    if let Some(report) = report {
        return report;
    }
    let lines: Vec<&str> = stderr.lines().collect();
    let tail = lines[lines.len().saturating_sub(STDERR_LINES)..].join("
");
    format!("ERREUR : le jeu n'a pas produit de rapport. Fin de stderr :
{tail}")
}

/// Nombre de lignes de stderr renvoyées en cas d'échec (rapport court).
const STDERR_LINES: usize = 20;

/// Lance le jeu sur `code` et renvoie le rapport (ou l'erreur).
pub async fn run(code: &str) -> anyhow::Result<String> {
    Ok(run_capture(|_| code.into(), false).await?.0)
}

/// Comme `run`, mais le script est construit à partir du dossier temporaire
/// (`make(dir)`), le jeu peut avoir le rendu (`--window`), et l'image
/// `dir/shot.png` est renvoyée si le script l'a produite.
pub async fn run_capture(
    make: impl FnOnce(&std::path::Path) -> String,
    window: bool,
) -> anyhow::Result<(String, Option<Vec<u8>>)> {
    let dir = scratch_dir()?;
    let (script, report) = (dir.join("scenario.rhai"), dir.join("report.json"));
    std::fs::write(&script, make(&dir))?;
    let cmd = parse_command(std::env::var("PLAYBENCH_GAME").ok());
    let mut command = tokio::process::Command::new(&cmd.program);
    command.args(&cmd.args).arg("--playbench").arg(&script);
    if window {
        command.arg("--window");
    }
    let output = command.env("PLAYBENCH_REPORT", &report).kill_on_drop(true).output().await?;
    let text = std::fs::read_to_string(&report).ok();
    let image = std::fs::read(dir.join(crate::screenshot::FILE)).ok();
    let _ = std::fs::remove_dir_all(&dir);
    Ok((format_result(text, &String::from_utf8_lossy(&output.stderr)), image))
}

/// Dossier temporaire unique pour une exécution.
fn scratch_dir() -> std::io::Result<std::path::PathBuf> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("playbench-mcp-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commande_par_defaut() {
        let c = parse_command(None);
        assert_eq!(c.program, "cargo");
        assert_eq!(c.args, ["run", "-q", "-p", "dungeon-keys", "--"]);
    }

    #[test]
    fn commande_personnalisee() {
        let c = parse_command(Some("target/debug/dungeon-keys.exe".into()));
        assert_eq!(c, GameCommand { program: "target/debug/dungeon-keys.exe".into(), args: vec![] });
    }

    #[test]
    fn le_rapport_est_renvoye_tel_quel() {
        assert_eq!(format_result(Some("{\"passed\":true}".into()), "bruit"), "{\"passed\":true}");
    }

    #[test]
    fn sans_rapport_on_renvoie_la_fin_de_stderr() {
        let stderr: String = (1..=30).map(|i| format!("l{i}\n")).collect();
        let out = format_result(None, &stderr);
        assert!(out.starts_with("ERREUR : le jeu n'a pas produit de rapport"));
        assert!(out.contains("l30") && out.contains("l11") && !out.contains("l10\n"));
    }
}
