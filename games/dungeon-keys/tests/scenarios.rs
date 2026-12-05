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
        assert(player().get("StandingOn") == "B", "sur B");"#;
    assert!(!run("sans_saut", code).passed);
}

#[test]
fn snapshot_apres_le_saut_decrit_la_salle() {
    let code = jump_scenario() + "\nsnapshot();";
    let r = run("01_jump.rhai", &code);
    let snap = &r.events.last().unwrap().detail;
    let line = |name: &str| snap.lines().find(|l| l.starts_with(name)).unwrap_or_default();
    assert_eq!(line("B "), "B pos=(200,100) Collider{size=(160,20) one_way=true}", "{snap}");
    let player = line("player ");
    assert!(player.starts_with("player pos=(200,126) Player"), "{snap}");
    assert!(player.contains("StandingOn(B)"), "{snap}");
    assert!(player.contains("Velocity((0,0))"), "{snap}");
}

#[test]
fn le_scenario_02_passe() {
    let code = std::fs::read_to_string("../../scenarios/02_key_door.rhai").unwrap();
    let r = run("02_key_door.rhai", &code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn sans_la_cle_la_porte_reste_fermee_et_bloque() {
    let code = r#"spawn_player("room2/key_side"); walk_to("door_north");
        assert(entity("door_north").get("Door").locked, "verrouillée");
        assert(player().pos().x < 1440.0, "bloqué avant la porte");"#;
    let r = run("sans_cle", code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn le_scenario_03_passe() {
    let code = std::fs::read_to_string("../../scenarios/03_crates.rhai").unwrap();
    let r = run("03_crates.rhai", &code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn une_poussee_trop_breve_ne_deplace_pas_la_caisse() {
    let code = r#"spawn_player("room3/start"); walk_to("crate_a"); press("right", 3);
        assert(entity("crate_a").cell().x == 6, "pas bougé");"#;
    let r = run("poussee_breve", code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn le_scenario_04_passe() {
    let code = std::fs::read_to_string("../../scenarios/04_patrol.rhai").unwrap();
    let r = run("04_patrol.rhai", &code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn sans_sauter_le_contact_coute_un_pv_puis_un_autre_au_retour() {
    let code = r#"spawn_player("room4/start"); step(150);
        assert(player().hp() == 2, "un seul PV perdu au passage");
        step(150); assert(player().hp() == 1, "touché au retour de patrouille");"#;
    let r = run("sans_saut", code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn le_scenario_05_passe() {
    let code = std::fs::read_to_string("../../scenarios/05_traps.rhai").unwrap();
    let r = run("05_traps.rhai", &code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn a_zero_pv_le_joueur_meurt_et_reapparait() {
    let code = r#"spawn_player("room4/start"); wait_until(|| last_event("death") != (), 600);
        assert(last_event("death") == "hp", "mort par PV");
        assert(last_event("respawn") == "room4/start", "réapparu");
        assert(player().hp() == 3, "PV restaurés");"#;
    let r = run("pv_a_zero", code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn le_scenario_06_passe() {
    let code = std::fs::read_to_string("../../scenarios/06_finale.rhai").unwrap();
    let r = run("06_finale.rhai", &code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn le_hud_suit_les_points_de_vie() {
    let code = r#"spawn_player("room4/start"); wait_until(|| player().hp() == 2, 300); step(1);
        assert(ui_text("hud/hp") == "PV 2", "HUD à jour");"#;
    let r = run("hud_pv", code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn interact_loin_du_levier_ne_fait_rien() {
    let code = r#"spawn_player("room5/start"); press("interact", 1);
        assert(events("victory").len() == 0, "pas de victoire");"#;
    let r = run("interact_loin", code);
    assert!(r.passed, "{}", r.summary());
}

/// Chaque fichier de `scenarios/` est un test de non-régression : un nouveau
/// scénario est couvert sans rien ajouter ici.
#[test]
fn tous_les_scenarios_passent() {
    let mut files: Vec<_> = std::fs::read_dir("../../scenarios").unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rhai"))
        .collect();
    files.sort();
    assert!(files.len() >= 7, "scénarios introuvables : {files:?}");
    let failed: Vec<String> = files.iter()
        .map(|p| run(&p.display().to_string(), &std::fs::read_to_string(p).unwrap()))
        .filter(|r| !r.passed)
        .map(|r| r.summary())
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
