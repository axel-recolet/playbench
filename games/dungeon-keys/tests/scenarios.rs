//! Scénarios exécutés sur le vrai jeu, sans fenêtre.

use bevy::prelude::*;
use dungeon_keys::GamePlugin;
use playbench::prelude::*;

fn run(name: &str, code: &str) -> Report {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped(), GamePlugin));
    run_script(app, name, code)
}

fn jump_scenario() -> String {
    std::fs::read_to_string("../../scenarios/01_jump.rhai").unwrap()
}

#[test]
fn le_scenario_01_passe() {
    let r = run("01_jump.rhai", &jump_scenario());
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn deux_executions_donnent_le_meme_rapport() {
    let a = serde_json::to_string(&run("01_jump.rhai", &jump_scenario())).unwrap();
    let b = serde_json::to_string(&run("01_jump.rhai", &jump_scenario())).unwrap();
    assert_eq!(a, b);
}

#[test]
fn sans_saut_le_joueur_n_atteint_pas_b() {
    let code = r#"spawn_player("room1/start"); press("right", 60); step(30);
        assert(player().on_platform("B"), "sur B");"#;
    assert!(!run("sans_saut", code).passed);
}
