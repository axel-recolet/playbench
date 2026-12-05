//! Teste l'API Rhai sur un faux jeu minimal : le joueur avance d'1 unité
//! par frame sur "right" (recule sur "left"), se tient sur "B" à partir de x = 10
//! bute sur un mur en x = 1000 et retourne en x = 5 s'il descend à x = -20. "runner" s'éloigne d'1 unité par frame.

use bevy::prelude::*;
use playbench::prelude::*;

/// Composants propres au faux jeu (hors contrat Playbench).
#[derive(Component, Default, Observable)]
struct StandingOn(Option<Entity>);

#[derive(Component, Observable)]
struct Door {
    locked: bool,
}

#[derive(Component, Observable)]
struct InRoom(String);

#[derive(Component, Observable)]
struct Inventory(Vec<String>);

#[derive(Component, Observable)]
struct Health {
    hp: i32,
}

fn fake_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()));
    app.observe::<StandingOn>().observe::<Door>().observe::<InRoom>();
    app.observe::<Inventory>().observe::<Health>();
    app.insert_resource(PlayerSpawner(spawn));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Name::new("start"), SpawnPoint, Transform::from_xyz(5.0, 0.0, 0.0)));
        c.spawn((Name::new("near_wall"), SpawnPoint, Transform::from_xyz(990.0, 0.0, 0.0)));
        c.spawn(Name::new("B"));
        for (name, x) in [("deep", -30.0), ("K", 12.0), ("L", 2.0), ("far", 2000.0), ("runner", 30.0)] {
            c.spawn((Name::new(name), Transform::from_xyz(x, 0.0, 0.0)));
        }
        c.spawn((Name::new("NE"), Transform::from_xyz(9.0, 4.0, 0.0)));
        c.spawn((Name::new("S"), Transform::from_xyz(5.0, -3.0, 0.0)));
        c.spawn((Name::new("hud/hp"), Text::new("PV 3")));
        c.spawn((Name::new("box"), Cell { x: 3, y: 0 }, Transform::from_xyz(40.0, 0.0, 0.0)));
        c.spawn((Name::new("door_n"), Door { locked: true }, Transform::default()));
    });
    app.add_systems(FixedUpdate, (walk, run_away, announce).chain());
    app
}

fn spawn(world: &mut World, at: Vec2) {
    let inv = Inventory(vec!["gem".into()]);
    let room = InRoom("hall".into());
    world.spawn((Player, StandingOn(None), inv, room, Health { hp: 3 }, Transform::from_translation(at.extend(0.0))));
}

fn walk(
    input: Res<VirtualInput>,
    mut q: Query<(&mut Transform, &mut StandingOn), With<Player>>,
    names: Query<(Entity, &Name)>,
) {
    for (mut t, mut on) in &mut q {
        if input.is_held("right") && t.translation.x < 1000.0 {
            t.translation.x += 1.0;
        }
        if input.is_held("left") {
            t.translation.x -= 1.0;
        }
        if input.is_held("up") {
            t.translation.y += 1.0;
        }
        if input.is_held("down") {
            t.translation.y -= 1.0;
        }
        if t.translation.x <= -20.0 {
            t.translation.x = 5.0; // trou : renvoie au départ
        }
        if t.translation.x >= 10.0 {
            on.0 = names.iter().find(|(_, n)| n.as_str() == "B").map(|(e, _)| e);
        }
    }
}

/// Signale le passage du joueur en x = 7.
fn announce(q: Query<&Transform, With<Player>>, mut out: MessageWriter<GameEvent>) {
    for t in &q {
        if t.translation.x == 7.0 {
            out.write(GameEvent { kind: "reached".into(), detail: "x=7".into() });
        }
    }
}

fn run_away(mut q: Query<(&Name, &mut Transform)>) {
    for (name, mut t) in &mut q {
        if name.as_str() == "runner" {
            t.translation.x += 1.0;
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
fn player_get_lit_un_composant_du_jeu() {
    let r = run(r#"spawn_player("start"); assert(player().get("StandingOn") == (), "en l'air");
        press("right", 5);
        assert(player().get("StandingOn") == "B", "sur B");
        assert(player().get("InRoom") == "hall", "salle");"#);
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

#[test]
fn walk_to_s_arrete_sur_la_cible() {
    let r = run(r#"spawn_player("start"); walk_to("K"); assert(player().pos().x == 12.0, "x");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 7);
}

#[test]
fn walk_to_marche_vers_la_gauche() {
    let r = run(r#"spawn_player("start"); walk_to("L"); assert(player().pos().x == 2.0, "x");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn walk_to_s_arrete_contre_un_obstacle() {
    let r = run(r#"spawn_player("near_wall"); walk_to("far"); assert(player().pos().x == 1000.0, "x");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn walk_to_echoue_si_la_cible_reste_hors_d_atteinte() {
    let r = run(r#"spawn_player("start"); walk_to("runner");"#);
    assert!(!r.passed);
    let err = r.events.iter().find(|e| e.kind == "script_error").unwrap();
    assert!(err.detail.contains("runner"), "{}", err.detail);
}

#[test]
fn walk_to_vers_une_cible_inconnue_est_une_erreur() {
    let r = run(r#"spawn_player("start"); walk_to("nulle_part");"#);
    assert_eq!(r.events[0].kind, "script_error");
}

#[test]
fn l_inventaire_du_jeu_se_lit_par_get() {
    let r = run(r#"spawn_player("start"); let inv = player().get("Inventory");
        assert(inv.contains("gem"), "gem"); assert(!inv.contains("key"), "pas de clé");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn entity_get_lit_l_etat_d_une_porte() {
    let r = run(r#"assert(entity("door_n").get("Door").locked, "verrouillée");"#);
    assert!(r.passed, "{}", r.summary());
    assert!(!run(r#"entity("absente").get("Door");"#).passed);
}

#[test]
fn entity_donne_la_position_et_la_case() {
    let r = run(r#"assert(entity("box").pos().x == 40.0, "x");
        assert(entity("box").cell().x == 3, "case x"); assert(entity("box").cell().y == 0, "case y");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn entity_inconnue_ou_sans_case_est_une_erreur() {
    assert!(!run(r#"entity("nulle_part").pos();"#).passed);
    assert!(!run(r#"entity("K").cell();"#).passed);
}

#[test]
fn les_points_de_vie_du_jeu_se_lisent_par_get() {
    let r = run(r#"spawn_player("start"); assert(player().get("Health").hp == 3, "3 PV");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn wait_until_avance_jusqu_a_la_condition() {
    let r = run(r#"let n = wait_until(|| entity("runner").pos().x >= 35.0, 100);
        assert(n == 5, "5 frames");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 5);
}

#[test]
fn wait_until_echoue_au_dela_du_maximum() {
    let r = run(r#"wait_until(|| false, 10);"#);
    assert!(!r.passed);
    assert_eq!(r.frames, 10);
    assert!(r.events[0].detail.contains("10 frames"), "{}", r.events[0].detail);
}

#[test]
fn les_evenements_du_jeu_vont_dans_le_rapport() {
    let r = run(r#"spawn_player("start"); press("right", 3);"#);
    let e = r.events.iter().find(|e| e.kind == "reached").expect("événement absent");
    assert_eq!((e.frame, e.detail.as_str()), (2, "x=7"));
}

#[test]
fn events_et_last_event_lisent_le_journal() {
    let r = run(r#"spawn_player("start"); press("right", 3);
        assert(events("reached") == ["x=7"], "liste"); assert(events("autre") == [], "vide");
        assert(last_event("reached") == "x=7", "dernier"); assert(last_event("autre") == (), "aucun");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn un_echec_affiche_les_derniers_evenements_du_jeu() {
    let r = run(r#"spawn_player("start"); press("right", 3); assert(false, "raté");"#);
    assert!(r.summary().contains("reached x=7"), "{}", r.summary());
}

#[test]
fn walk_to_s_arrete_si_le_joueur_est_renvoye_en_arriere() {
    let r = run(r#"spawn_player("start"); walk_to("deep"); assert(player().pos().x == 5.0, "x");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 25);
}

#[test]
fn ui_text_lit_un_texte_nomme() {
    let r = run(r#"assert(ui_text("hud/hp") == "PV 3", "texte");"#);
    assert!(r.passed, "{}", r.summary());
    assert!(!run(r#"ui_text("absent");"#).passed);
}

#[test]
fn hold_maintient_plusieurs_actions_a_la_fois() {
    let r = run(r#"spawn_player("start"); hold(["right", "left"], 3); hold(["right"], 2);
        assert(player().pos().x == 7.0, "x");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 5);
}

#[test]
fn screenshot_sans_rendu_explique_qu_il_faut_window() {
    let r = run(r#"step(2); screenshot("shot.png");"#);
    assert!(!r.passed);
    let err = r.events.iter().find(|e| e.kind == "script_error").unwrap();
    assert!(err.detail.contains("--window"), "{}", err.detail);
    assert_eq!(r.frames, 2);
}

#[test]
fn assertion_echouee_sans_rendu_pas_de_capture_ni_erreur() {
    let r = run(r#"assert(false, "a"); assert(false, "b");"#);
    assert_eq!(r.assertions.len(), 2);
    assert!(r.events.iter().all(|e| e.kind != "screenshot" && e.kind != "script_error"));
}

#[test]
fn hold_until_maintient_jusqu_a_la_condition_puis_relache() {
    let r = run(r#"spawn_player("start");
        let n = hold_until(["right"], || player().pos().x >= 10.0, 100);
        assert(n == 5, "5 frames");
        step(3);
        assert(player().pos().x == 10.0, "relâché après");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 8);
}

#[test]
fn hold_until_echoue_apres_max_et_relache() {
    let r = run(r#"spawn_player("start"); hold_until(["right"], || false, 4);"#);
    assert!(!r.passed);
    assert_eq!(r.frames, 4);
    let r = run(r#"spawn_player("start");
        try { hold_until(["right"], || false, 4); } catch {}
        step(2); assert(player().pos().x == 9.0, "relâché malgré l'erreur");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn walk_to_avance_en_diagonale_vers_une_cible_2d() {
    let r = run(r#"spawn_player("start"); walk_to("NE");
        assert(player().pos().x == 9.0, "x"); assert(player().pos().y == 4.0, "y");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 4);
}

#[test]
fn walk_to_descend_sans_bouger_en_x() {
    let r = run(r#"spawn_player("start"); walk_to("S");
        assert(player().pos().x == 5.0, "x"); assert(player().pos().y == -3.0, "y");"#);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.frames, 3);
}
