//! Exploration à graine fixe. Faux jeu : "right" avance d'1 unité par frame,
//! "left" recule ; un mur bloque en x = 20 ; en x < -5, le joueur meurt et
//! réapparaît en 0 (événement "death").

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
    app.add_systems(FixedUpdate, walk);
    app
}

fn walk(input: Res<VirtualInput>, mut q: Query<&mut Transform, With<Player>>, mut out: MessageWriter<GameEvent>) {
    let held = |a: &str| input.held.iter().any(|h| h == a);
    for mut t in &mut q {
        t.translation.x = (t.translation.x + held("right") as i32 as f32 - held("left") as i32 as f32).min(20.0);
        if t.translation.x < -5.0 {
            t.translation.x = 0.0;
            out.write(GameEvent { kind: "death".into(), detail: "fall".into() });
        }
    }
}

fn run(code: &str) -> Report {
    run_script(fake_app(), "t.rhai", code)
}

fn replay(r: &Report) -> String {
    r.events.iter().find(|e| e.kind == "replay").map(|e| e.detail.clone()).expect("script de replay attendu")
}

#[test]
fn sans_probleme_l_exploration_passe_et_renvoie_les_frames() {
    let r = run(r#"spawn_player("start");
        let res = explore(#{ seed: 1, frames: 300, actions: #{ right: 1, left: 1 }, stall: 1000, deaths: 0 });
        assert(res.frames == 300 && !res.found, "rien trouvé");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn un_blocage_est_rapporte() {
    let r = run(r#"spawn_player("start"); explore(#{ seed: 1, frames: 500, actions: #{ right: 1 }, stall: 60 });"#);
    let a = r.assertions.iter().find(|a| !a.ok).expect("blocage attendu");
    assert!(a.expr.contains("aucune nouvelle zone"), "{}", a.expr);
    assert_eq!(a.frame, 60, "x de 0 à 20 : une seule case, plus rien de nouveau après 60 frames");
}

#[test]
fn une_violation_d_invariant_arrete_l_exploration() {
    let r = run(r#"spawn_player("start"); invariant("x < 10", || player().pos().x < 10.0);
        let res = explore(#{ seed: 3, frames: 2000, actions: #{ right: 3, left: 1 } });
        assert(res.found, "trouvé");"#);
    assert!(r.frames < 2000, "arrêt à la première violation");
    assert!(replay(&r).contains("hold("), "{}", replay(&r));
}

#[test]
fn un_joueur_qui_tourne_en_rond_sans_progresser_est_rapporte() {
    let r = run(r#"spawn_player("start");
        explore(#{ seed: 1, frames: 3000, actions: #{ right: 2, left: 1 }, stall: 300, deaths: 0 });"#);
    let a = r.assertions.iter().find(|a| !a.ok).expect("absence de progrès attendue");
    assert!(a.expr.contains("aucune nouvelle zone"), "{}", a.expr);
}

#[test]
fn des_morts_repetees_sont_rapportees() {
    let r = run(r#"spawn_player("start"); explore(#{ seed: 2, frames: 3000, actions: #{ left: 1 }, deaths: 3 });"#);
    assert!(r.assertions.iter().any(|a| !a.ok && a.expr.contains("morts")), "{}", r.summary());
}

#[test]
fn meme_graine_meme_exploration_et_le_replay_reproduit_le_cas() {
    let code = r#"spawn_player("start"); invariant("x < 10", || player().pos().x < 10.0);
        explore(#{ seed: 7, frames: 2000, actions: #{ right: 2, left: 1 }, deaths: 0 });"#;
    let (a, b) = (run(code), run(code));
    assert_eq!(replay(&a), replay(&b));
    let setup = r#"spawn_player("start"); invariant("x < 10", || player().pos().x < 10.0);"#;
    let again = run(&format!("{setup}\n{}", replay(&a)));
    let frame = |r: &Report| r.assertions.iter().find(|a| !a.ok).map(|a| a.frame);
    assert_eq!(frame(&again), frame(&a), "le replay retrouve la violation à la même frame");
}

#[test]
fn graines_differentes_explorations_differentes() {
    let code = |seed: u32| format!(r#"spawn_player("start"); invariant("x < 10", || player().pos().x < 10.0);
        explore(#{{ seed: {seed}, frames: 2000, actions: #{{ right: 1, left: 1 }}, deaths: 0 }});"#);
    assert_ne!(replay(&run(&code(1))), replay(&run(&code(2))));
}

#[test]
fn l_option_segment_borne_la_duree_des_segments() {
    let longest = |seg: u32| {
        let r = run(&format!(r#"spawn_player("start");
            explore(#{{ seed: 1, frames: 2000, actions: #{{ right: 1 }}, deaths: 0, stall: 500, segment: {seg} }});"#));
        let n = |l: &str| l.rsplit(", ").next().unwrap().trim_end_matches(");").parse::<u64>().unwrap();
        replay(&r).lines().filter(|l| l.starts_with("hold")).map(n).max().unwrap()
    };
    assert!(longest(3) <= 3);
    assert!(longest(200) > 30, "segments plus longs que le défaut");
}

#[test]
fn atteindre_le_but_arrete_l_exploration_sans_signaler_de_blocage() {
    // x = 20 est la fin du niveau : sans but, ce serait un blocage.
    let r = run(r#"spawn_player("start");
        let res = explore(#{ seed: 1, frames: 500, actions: #{ right: 1 }, stall: 60, goal: || player().pos().x >= 20.0 });
        assert(res.reached && !res.found, "but atteint, rien signalé");"#);
    assert!(r.passed, "{}", r.summary());
    assert!(r.frames < 60, "arrêt dès le but atteint, frame {}", r.frames);
}
