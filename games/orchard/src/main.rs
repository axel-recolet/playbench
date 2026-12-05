//! Orchard : `--playbench chemin.rhai` exécute un scénario sans fenêtre,
//! `--window` le montre ; `--record chemin.rhai` enregistre la partie au clavier.

fn main() -> bevy::app::AppExit {
    let args: Vec<String> = std::env::args().collect();
    let value = |flag: &str| {
        let i = args.iter().position(|a| a == flag)?;
        args.get(i + 1).map(Into::into)
    };
    let scenario = value("--playbench");
    let record = value("--record");
    let headless = scenario.is_some() && !args.iter().any(|a| a == "--window");
    orchard::app(scenario, record, headless).run()
}
