//! Replay : génération d'un script Rhai à partir d'une session enregistrée.

use bevy::prelude::*;
use playbench::prelude::*;
use playbench::record::{FinalState, Recording, to_script};

fn ticks(spec: &[(&[&str], usize)]) -> Vec<Vec<String>> {
    spec.iter()
        .flat_map(|(held, n)| std::iter::repeat_n(held.iter().map(|a| a.to_string()).collect(), *n))
        .collect()
}

#[test]
fn les_ticks_identiques_sont_compresses() {
    let rec = Recording {
        spawn: "room1/start".into(),
        ticks: ticks(&[(&[], 10), (&["right"], 60), (&["jump", "right"], 1), (&["right", "jump"], 2)]),
        ..Default::default()
    };
    let end = FinalState { pos: Vec2::new(200.0, 126.004), observed: vec![] };
    let script = to_script(&rec, &end);
    let body: Vec<&str> = script.lines().filter(|l| !l.starts_with("//")).collect();
    assert_eq!(
        body,
        [r#"spawn_player("room1/start");"#, "step(10);", r#"press("right", 60);"#, r#"hold(["jump", "right"], 3);"#]
    );
}

#[test]
fn l_etat_final_est_propose_en_commentaire_pas_verifie() {
    let rec = Recording { spawn: "s".into(), ..Default::default() };
    let end = FinalState { pos: Vec2::new(200.0, 126.004), observed: vec![] };
    let script = to_script(&rec, &end);
    assert!(script.contains(r#"// assert(player().pos().x > 199.99 && player().pos().x < 200.01, "x final = 200");"#), "{script}");
    assert!(!script.lines().any(|l| l.starts_with("assert")), "aucune assertion active : {script}");
}

#[test]
fn composants_finaux_proposes_en_commentaire() {
    let rec = Recording { spawn: "s".into(), ..Default::default() };
    let observed = vec![("InRoom".into(), r#""room4""#.into()), ("Armed".into(), "true".into())];
    let end = FinalState { pos: Vec2::ZERO, observed };
    let script = to_script(&rec, &end);
    assert!(script.contains(r#"// assert(player().get("InRoom") == "room4", "InRoom final");"#), "{script}");
    assert!(script.contains(r#"// assert(player().get("Armed") == true, "Armed final");"#), "{script}");
}

/// Composants propres au faux jeu : une map et une liste, rejouées elles aussi.
#[derive(Component, Observable)]
struct Health {
    hp: i32,
}

#[derive(Component, Observable)]
struct Inventory(Vec<String>);

/// Faux jeu : le joueur apparaît sur "start" et avance d'1 unité par tick sur "right".
fn fake_app(plugin: playbench::PlaybenchPlugin) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, plugin));
    app.observe::<Health>().observe::<Inventory>();
    app.insert_resource(PlayerSpawner(|w, at| {
        let state = (Health { hp: 2 }, Inventory(vec!["gem".into()]));
        w.spawn((Player, state, Transform::from_translation(at.extend(0.0))));
    }));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Name::new("start"), SpawnPoint, Transform::from_xyz(5.0, 0.0, 0.0)));
    });
    app.add_systems(PostStartup, |w: &mut World| {
        if *w.resource::<TimeMode>() != TimeMode::Stepped {
            w.resource::<PlayerSpawner>().0(w, Vec2::new(5.0, 0.0));
        }
    });
    app.add_systems(FixedUpdate, |i: Res<VirtualInput>, mut q: Query<&mut Transform, With<Player>>| {
        for mut t in &mut q {
            t.translation.x += f32::from(u8::from(i.is_held("right")));
        }
    });
    app
}

fn update_holding(app: &mut App, held: &[&str], n: usize) {
    for _ in 0..n {
        app.world_mut().resource_mut::<VirtualInput>().held = held.iter().map(|a| a.to_string()).collect();
        app.update();
    }
}

#[test]
fn une_session_enregistree_se_rejoue_a_l_identique() {
    let path = std::env::temp_dir().join("playbench_record_test.rhai");
    let mut app = fake_app(playbench::PlaybenchPlugin { record: Some(path.clone()), ..default() });
    app.finish();
    app.cleanup();
    app.update(); // démarrage : apparition du joueur, aucun tick fixe.
    update_holding(&mut app, &["right"], 3);
    update_holding(&mut app, &[], 1);
    app.world_mut().write_message(AppExit::Success);
    update_holding(&mut app, &[], 1);
    let script = std::fs::read_to_string(&path).expect("script écrit à la sortie");
    assert!(script.contains("spawn_player(\"start\");\npress(\"right\", 3);\nstep(2);"), "{script}");
    let replay = run_script(fake_app(playbench::PlaybenchPlugin::stepped()), "replay", &script);
    assert!(replay.passed, "{}\n{script}", replay.summary());
    assert!(script.contains(r#"get("Health") == #{"hp": 2}"#), "{script}");
    assert!(script.contains(r#"get("Inventory") == ["gem"]"#), "{script}");
    assert_eq!(replay.assertions.len(), 0, "le replay reproduit, il ne vérifie rien d'office");
}

/// Comme `bevy_window` : la sortie est émise dans `Last` (fenêtre fermée), et
/// `OnAppExitSystems` est ordonné après.
#[test]
fn le_replay_est_ecrit_quand_la_sortie_est_emise_dans_last() {
    #[derive(Resource)]
    struct CloseNow;
    let path = std::env::temp_dir().join("playbench_record_last_test.rhai");
    let _ = std::fs::remove_file(&path);
    let mut app = fake_app(playbench::PlaybenchPlugin { record: Some(path.clone()), ..default() });
    let close = |c: Option<Res<CloseNow>>, mut exit: MessageWriter<AppExit>| {
        if c.is_some() {
            exit.write(AppExit::Success);
        }
    };
    app.add_systems(Last, close);
    app.configure_sets(Last, bevy::app::OnAppExitSystems.after(close));
    app.finish();
    app.cleanup();
    app.update();
    update_holding(&mut app, &["right"], 2);
    app.insert_resource(CloseNow);
    update_holding(&mut app, &[], 1);
    assert!(app.should_exit().is_some());
    let script = std::fs::read_to_string(&path).expect("script écrit avant la sortie");
    assert!(script.contains("press(\"right\", 2);"), "{script}");
}
