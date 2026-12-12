//! Branchement en deux lignes : `PlaybenchPlugin::from_args` et `default_plugins`.

use bevy::prelude::*;
use playbench::prelude::*;
use std::path::PathBuf;

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[test]
fn from_args_lit_scenario_record_et_window() {
    let p = PlaybenchPlugin::from_args(args(&["jeu", "--playbench", "s.rhai"]));
    assert_eq!(p.scenario, Some(PathBuf::from("s.rhai")));
    assert!(p.headless());
    let p = PlaybenchPlugin::from_args(args(&["jeu", "--playbench", "s.rhai", "--window"]));
    assert!(!p.headless());
    let p = PlaybenchPlugin::from_args(args(&["jeu", "--record", "r.rhai"]));
    assert_eq!((p.record, p.scenario.is_none()), (Some(PathBuf::from("r.rhai")), true));
    assert!(!PlaybenchPlugin::from_args(args(&["jeu"])).headless());
}

#[test]
fn default_plugins_sans_fenetre_executent_un_scenario() {
    let mut app = App::new();
    app.add_plugins((playbench::default_plugins(true), PlaybenchPlugin::stepped()));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Player, Transform::default()));
    });
    let r = run_script(app, "t.rhai", r#"step(5); assert(player().pos().x == 0.0, "ok");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn sans_gpu_pas_de_capture_au_premier_echec() {
    let mut app = App::new();
    app.add_plugins((playbench::default_plugins(true), PlaybenchPlugin::stepped()));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Player, Transform::default()));
    });
    let r = run_script(app, "t.rhai", r#"assert(false, "échec");"#);
    assert!(!r.events.iter().any(|e| e.kind.starts_with("screenshot")), "{:?}", r.events);
}

#[test]
fn plugins_du_jeu_gardent_leur_fenetre_mais_passent_sans_fenetre() {
    // Un jeu existant configure souvent sa fenêtre : Playbench doit l'écraser en scénario.
    let window = bevy::window::WindowPlugin { primary_window: Some(Window::default()), ..default() };
    let pb = PlaybenchPlugin::from_args(args(&["jeu", "--playbench", "s.rhai"]));
    let mut app = App::new();
    app.add_plugins((pb.plugins(DefaultPlugins.set(window)), PlaybenchPlugin::stepped()));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Player, Transform::default()));
    });
    let r = run_script(app, "t.rhai", r#"step(5); assert(player().pos().x == 0.0, "ok");"#);
    assert!(r.passed, "{}", r.summary());
}
