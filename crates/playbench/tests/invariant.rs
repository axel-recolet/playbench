//! Invariants : règles déclarées une fois, vérifiées après chaque frame.
//! Faux jeu : le joueur avance d'1 unité par frame sur "right".

use bevy::prelude::*;
use playbench::prelude::*;

fn fake_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()));
    app.insert_resource(PlayerSpawner(|world, at| {
        world.spawn((Player, Transform::from_translation(at.extend(0.0))));
    }));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Name::new("start"), SpawnPoint, Transform::default()));
    });
    app.add_systems(FixedUpdate, |input: Res<VirtualInput>, mut q: Query<&mut Transform, With<Player>>| {
        if input.held.iter().any(|a| a == "right") {
            for mut t in &mut q {
                t.translation.x += 1.0;
            }
        }
    });
    app
}

fn run(code: &str) -> Report {
    run_script(fake_app(), "t.rhai", code)
}

#[test]
fn un_invariant_respecte_ne_fait_pas_echouer() {
    let r = run(r#"spawn_player("start"); invariant("x < 100", || player().pos().x < 100.0); press("right", 50);"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn la_premiere_violation_est_rapportee_avec_sa_frame() {
    let r = run(r#"spawn_player("start"); invariant("x < 10", || player().pos().x < 10.0); press("right", 50);"#);
    assert!(!r.passed);
    let failed: Vec<_> = r.assertions.iter().filter(|a| !a.ok).collect();
    assert_eq!(failed.len(), 1, "une seule violation rapportée : {}", r.summary());
    assert_eq!(failed[0].expr, "invariant : x < 10");
    assert_eq!(failed[0].frame, 10);
    assert!(r.events.iter().any(|e| e.kind == "fail_view"), "vue ASCII attendue");
}

#[test]
fn les_invariants_sont_verifies_aussi_pendant_wait_until() {
    let r = run(
        r#"spawn_player("start"); invariant("x < 10", || player().pos().x < 10.0);
        hold_until(["right"], || player().pos().x >= 20.0, 100);"#,
    );
    assert_eq!(r.assertions.iter().find(|a| !a.ok).map(|a| a.frame), Some(10));
}

#[test]
fn une_erreur_dans_l_invariant_compte_comme_violation() {
    let r = run(r#"spawn_player("start"); invariant("casse", || entity("absent").pos().x > 0.0); step(3);"#);
    let a = r.assertions.iter().find(|a| !a.ok).expect("violation attendue");
    assert_eq!(a.frame, 1);
    assert!(a.detail.as_deref().unwrap_or("").contains("absent"), "{:?}", a.detail);
}
