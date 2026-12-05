//! Dungeon Keys : `--playbench chemin.rhai` exécute un scénario sans fenêtre,
//! `--window` le montre dans une fenêtre ; `--record chemin.rhai` enregistre la
//! partie jouée au clavier et écrit son script de replay à la fermeture.

fn main() -> bevy::app::AppExit {
    let args: Vec<String> = std::env::args().collect();
    let value = |flag: &str| {
        let i = args.iter().position(|a| a == flag)?;
        args.get(i + 1).map(Into::into)
    };
    let scenario = value("--playbench");
    let record = value("--record");
    let headless = scenario.is_some() && !args.iter().any(|a| a == "--window");
    dungeon_keys::app(scenario, record, headless).run()
}
