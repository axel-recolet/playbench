//! Scénarios d'Orchard exécutés sans fenêtre.

use bevy::prelude::*;
use orchard::GamePlugin;
use playbench::prelude::*;

fn run(name: &str, code: &str) -> Report {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped(), GamePlugin));
    run_script(app, name, code)
}

#[test]
fn tous_les_scenarios_passent() {
    let mut files: Vec<_> = std::fs::read_dir("scenarios").unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rhai"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    let failed: Vec<String> = files.iter()
        .map(|p| run(&p.display().to_string(), &std::fs::read_to_string(p).unwrap()))
        .filter(|r| !r.passed)
        .map(|r| r.summary())
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn deplacement_diagonal_et_mur_du_verger() {
    let r = run("diag", r#"spawn_player("start"); hold(["left", "down"], 10);
        assert(player().pos().x == -20.0 && player().pos().y == -20.0, "diagonale");
        hold(["left"], 400); assert(player().pos().x == -300.0, "bloqué au bord");"#);
    assert!(r.passed, "{}", r.summary());
}
