//! Dungeon Keys : `--playbench chemin.rhai` exécute un scénario sans fenêtre,
//! `--window` le montre dans une fenêtre.

fn main() -> bevy::app::AppExit {
    let args: Vec<String> = std::env::args().collect();
    let scenario = args
        .iter()
        .position(|a| a == "--playbench")
        .and_then(|i| args.get(i + 1))
        .map(Into::into);
    let headless = scenario.is_some() && !args.iter().any(|a| a == "--window");
    dungeon_keys::app(scenario, headless).run()
}
