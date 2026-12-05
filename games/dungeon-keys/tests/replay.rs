//! Replay sur le vrai jeu : une session enregistrée se rejoue à l'identique.
//! Sans fenêtre ni clavier, la partie « humaine » est simulée via `VirtualInput`.

use bevy::prelude::*;
use dungeon_keys::GamePlugin;
use playbench::prelude::*;

fn update_holding(app: &mut App, held: &[&str], n: usize) {
    for _ in 0..n {
        app.world_mut().resource_mut::<VirtualInput>().held = held.iter().map(|a| a.to_string()).collect();
        app.update();
    }
}

#[test]
fn une_partie_enregistree_se_rejoue_sur_le_jeu() {
    let path = std::env::temp_dir().join("dungeon_keys_replay_test.rhai");
    let mut app = App::new();
    let record = PlaybenchPlugin { record: Some(path.clone()), ..default() };
    app.add_plugins((MinimalPlugins, record, GamePlugin));
    app.finish();
    app.cleanup();
    app.update();
    update_holding(&mut app, &["right"], 50);
    update_holding(&mut app, &["right", "jump"], 2);
    update_holding(&mut app, &["right"], 20);
    update_holding(&mut app, &[], 30);
    app.world_mut().write_message(AppExit::Success);
    app.update();
    let script = std::fs::read_to_string(&path).expect("script de replay");
    assert!(script.contains(r#"hold(["jump", "right"], 2);"#), "{script}");
    let mut replay = App::new();
    replay.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped(), GamePlugin));
    // L'humain décommente ce qu'il attend : ici tout, qui doit être exact au replay.
    let marked = script.replace("// assert(", "assert(");
    let r = run_script(replay, "replay", &marked);
    assert!(r.passed, "{}\n{marked}", r.summary());
    assert_eq!(r.assertions.len(), 7, "x, y, Inventory, Health, StandingOn, RespawnAt, InRoom");
    assert!(script.contains(r#"player().get("Health") == #{"hp": 3}"#), "{script}");
    assert!(script.contains(r#"player().get("InRoom") == "room1""#), "{script}");
}
