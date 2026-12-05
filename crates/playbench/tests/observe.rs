//! État sémantique : `#[derive(Observable)]` et `snapshot`.

use bevy::prelude::*;
use playbench::prelude::*;

#[derive(Component, Observable)]
struct Hero;

#[derive(Component, Observable)]
struct Stats {
    hp: i32,
    speed: f32,
    #[observe(skip)]
    _secret: u8,
}

#[derive(Component, Observable)]
struct Target(Option<Entity>, Vec2, bool);

fn world() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()))
        .observe::<Hero>()
        .observe::<Stats>()
        .observe::<Target>();
    let world = app.world_mut();
    let b = world.spawn((Name::new("B"), Transform::from_xyz(1.0, 2.0, 0.0))).id();
    let hero = world
        .spawn((
            Name::new("hero"),
            Hero,
            Stats { hp: 3, speed: 1.5, _secret: 9 },
            Target(Some(b), Vec2::new(0.25, -1.0), true),
            Transform::from_xyz(10.0, 20.5, 0.0),
        ))
        .id();
    world.spawn(Name::new("decor"));
    (app, hero)
}

#[test]
fn unit_struct_named_struct_et_tuple_struct() {
    let (app, hero) = world();
    let w = app.world();
    let e = w.entity(hero);
    assert_eq!(e.get::<Hero>().unwrap().observe(w), "Hero");
    assert_eq!(e.get::<Stats>().unwrap().observe(w), "Stats{hp=3 speed=1.5}");
    assert_eq!(e.get::<Target>().unwrap().observe(w), "Target(B (0.25,-1) true)");
}

#[test]
fn snapshot_liste_les_entites_observees_triees_par_nom() {
    let (mut app, _) = world();
    assert_eq!(
        snapshot(app.world_mut()),
        "hero pos=(10,20.5) Hero Stats{hp=3 speed=1.5} Target(B (0.25,-1) true)"
    );
}

#[test]
fn snapshot_rhai_renvoie_le_texte_et_l_ajoute_au_rapport() {
    let (app, _) = world();
    let r = run_script(app, "t", r#"let s = snapshot(); assert(s.contains("Hero"), "hero");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.events[0].kind, "snapshot");
    assert!(!r.summary().contains("snapshot"), "le résumé reste court");
}

#[test]
fn inventaire_et_porte_apparaissent_dans_le_snapshot() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()));
    let inv = Inventory(vec!["a".into(), "b".into()]);
    app.world_mut().spawn((Name::new("bag"), inv, Door { locked: true }, Transform::default()));
    let snap = snapshot(app.world_mut());
    assert_eq!(snap, "bag pos=(0,0) Inventory([a,b]) Door{locked=true}", "{snap}");
}
