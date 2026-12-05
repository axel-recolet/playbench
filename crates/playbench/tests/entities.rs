//! Requêtes multi-entités : `entities_with(comp)`. Faux jeu : deux caisses
//! nommées et une sans nom (comme les briques de Breakout) ; "crate_a" avance d'1 unité par frame.

use bevy::prelude::*;
use playbench::prelude::*;

#[derive(Component, Observable)]
struct Crate;

fn fake_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()));
    app.observe::<Crate>();
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Name::new("crate_b"), Crate, Transform::from_xyz(5.0, 0.0, 0.0)));
        c.spawn((Name::new("crate_a"), Crate, Transform::from_xyz(0.0, 0.0, 0.0)));
        c.spawn((Crate, Transform::default()));
        c.spawn((Name::new("wall"), Transform::default()));
    });
    app.add_systems(FixedUpdate, |mut q: Query<(&Name, &mut Transform)>| {
        for (n, mut t) in &mut q {
            if n.as_str() == "crate_a" {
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
fn renvoie_les_entites_portant_le_composant_nommees_d_abord() {
    let r = run(r#"let c = entities_with("Crate");
        assert(c.len() == 3, "2 caisses nommées et une sans nom");
        assert(c[0].name() == "crate_a" && c[1].name() == "crate_b", "nommées, triées");
        assert(c[1].pos().x == 5.0, "poignée utilisable");
        assert(c[2].pos().x == 0.0, "entité sans nom utilisable");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn composant_non_observe_est_une_erreur() {
    let r = run(r#"entities_with("Door");"#);
    assert!(!r.passed);
    assert!(r.summary().contains("composant non observé"), "{}", r.summary());
}

#[test]
fn un_invariant_sur_toutes_les_entites_d_un_type() {
    let r = run(r#"invariant("caisses x < 10", || entities_with("Crate").all(|c| c.pos().x < 10.0)); step(20);"#);
    assert_eq!(r.assertions.iter().find(|a| !a.ok).map(|a| a.frame), Some(10));
}
