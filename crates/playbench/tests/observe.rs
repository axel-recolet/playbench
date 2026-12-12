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
        "B pos=(1,2)\nhero pos=(10,20.5) Hero Stats{hp=3 speed=1.5} Target(B (0.25,-1) true)"
    );
}

#[test]
fn snapshot_montre_les_entites_nommees_placees_sans_composant_observe() {
    // Clés, piques, décor nommé : l'agent doit les voir sans annotation du jeu.
    let (mut app, _) = world();
    let snap = snapshot(app.world_mut());
    assert!(snap.lines().any(|l| l == "B pos=(1,2)"), "{snap}");
    assert!(!snap.contains("decor"), "sans Transform, pas de ligne : {snap}");
}

#[test]
fn snapshot_marque_les_points_d_apparition() {
    let (mut app, _) = world();
    app.world_mut().spawn((Name::new("room/start"), SpawnPoint, Transform::from_xyz(5.0, 0.0, 0.0)));
    let snap = snapshot(app.world_mut());
    assert!(snap.lines().any(|l| l == "room/start pos=(5,0) SpawnPoint"), "{snap}");
}

#[test]
fn print_et_debug_vont_dans_le_rapport() {
    let (app, _) = world();
    let r = run_script(app, "t", r#"print("bonjour"); debug(42);"#);
    let prints: Vec<&str> = r.events.iter().filter(|e| e.kind == "print").map(|e| e.detail.as_str()).collect();
    assert_eq!(prints, ["bonjour", "42"]);
}

#[test]
fn un_print_trop_long_est_tronque() {
    let (app, _) = world();
    let r = run_script(app, "t", r#"let s = ""; for i in 0..1000 { s += "x"; } print(s);"#);
    let e = r.events.iter().find(|e| e.kind == "print").unwrap();
    assert!(e.detail.chars().count() <= 301 && e.detail.ends_with('…'), "{}", e.detail.len());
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
fn une_liste_apparait_dans_le_snapshot() {
    #[derive(Component, Observable)]
    struct Inventory(Vec<String>);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()));
    app.observe::<Inventory>();
    let inv = Inventory(vec!["a".into(), "b".into()]);
    app.world_mut().spawn((Name::new("bag"), inv, Transform::default()));
    let snap = snapshot(app.world_mut());
    assert_eq!(snap, "bag pos=(0,0) Inventory([a,b])", "{snap}");
}

fn check(code: &str) {
    let (app, _) = world();
    let r = run_script(app, "t", code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn get_lit_les_champs_nommes_en_map() {
    check(r#"let s = entity("hero").get("Stats");
        assert(s.hp == 3, "hp"); assert(s.speed == 1.5, "speed");
        assert(!s.contains("_secret"), "champ masqué absent");"#);
}

#[test]
fn get_unit_struct_vaut_vrai_et_composant_absent_unit() {
    check(r#"assert(entity("hero").get("Hero") == true, "présent");
        assert(entity("B").get("Hero") == (), "absent");"#);
}

#[test]
fn get_tuple_struct_donne_un_tableau_et_l_entite_par_son_nom() {
    check(r#"let t = entity("hero").get("Target");
        assert(t[0] == "B", "entité"); assert(t[1].x == 0.25, "vec2"); assert(t[2] == true, "bool");"#);
}

#[test]
fn get_composant_non_observe_est_une_erreur() {
    let (app, _) = world();
    let r = run_script(app, "t", r#"entity("hero").get("Inconnu");"#);
    let err = r.events.iter().find(|e| e.kind == "script_error").expect("erreur attendue");
    assert!(err.detail.contains("Inconnu"), "{}", err.detail);
}

#[test]
fn snapshot_montre_les_entites_sans_nom_portant_un_composant_observe() {
    // Jeu tiers (RPG externe) : ennemis et joueur sans `Name`, snapshot vide sinon.
    let (mut app, _) = world();
    let w = app.world_mut();
    let e = w.spawn((Stats { hp: 1, speed: 0.0, _secret: 0 }, Transform::from_xyz(3.0, 4.0, 0.0))).id();
    w.spawn((Player, Transform::from_xyz(7.0, 8.0, 0.0)));
    w.spawn(Transform::default()); // décor anonyme : pas de ligne
    let snap = snapshot(app.world_mut());
    let line = format!("#{} pos=(3,4) Stats{{hp=1 speed=0}}", e.index());
    assert!(snap.lines().any(|l| l == line), "{snap}");
    assert!(snap.lines().any(|l| l.starts_with("player pos=(7,8)")), "{snap}");
    assert_eq!(snap.lines().count(), 4, "{snap}");
}
