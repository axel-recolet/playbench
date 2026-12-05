//! Teste l'API Rhai sur un faux jeu minimal : le joueur avance d'1 unité
//! par frame sur "right" et se tient sur "B" à partir de x = 10.

use bevy::prelude::*;
use playbench::prelude::*;

fn fake_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()));
    app.insert_resource(PlayerSpawner(spawn));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Name::new("start"), SpawnPoint, Transform::from_xyz(5.0, 0.0, 0.0)));
        c.spawn(Name::new("B"));
    });
    app.add_systems(FixedUpdate, walk);
    app
}

fn spawn(world: &mut World, at: Vec2) {
    world.spawn((Player, StandingOn(None), Transform::from_translation(at.extend(0.0))));
}

fn walk(
    input: Res<VirtualInput>,
    mut q: Query<(&mut Transform, &mut StandingOn), With<Player>>,
    names: Query<(Entity, &Name)>,
) {
    for (mut t, mut on) in &mut q {
        if input.is_held("right") {
            t.translation.x += 1.0;
        }
        if t.translation.x >= 10.0 {
            on.0 = names.iter().find(|(_, n)| n.as_str() == "B").map(|(e, _)| e);
        }
    }
}

fn run(code: &str) -> Report {
    run_script(fake_app(), "test.rhai", code)
}

#[test]
fn press_avance_le_temps_et_deplace_le_joueur() {
    let r = run(r#"spawn_player("start"); press("right", 3); assert(player().pos().x == 8.0, "x");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 3);
}

#[test]
fn step_sans_entree_ne_deplace_pas() {
    let r = run(r#"spawn_player("start"); step(4); assert(player().pos().x == 5.0, "x");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 4);
}

#[test]
fn on_platform_reconnait_la_plateforme_nommee() {
    let r = run(r#"spawn_player("start"); press("right", 5);
        assert(player().on_platform("B"), "sur B");
        assert(!player().on_platform("C"), "pas sur C");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn une_assertion_fausse_fait_echouer() {
    let r = run(r#"spawn_player("start"); assert(false, "toujours faux");"#);
    assert!(!r.passed);
    assert_eq!(r.assertions[0].expr, "toujours faux");
}

#[test]
fn une_erreur_rhai_est_rapportee() {
    let r = run(r#"spawn_player("nulle_part");"#);
    assert!(!r.passed);
    assert_eq!(r.events[0].kind, "script_error");
}
