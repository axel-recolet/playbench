//! Enregistrement d'un jeu qui lit le clavier directement (comme Breakout) : sans
//! couche d'actions, ce sont les touches pressées qui sont enregistrées.

use bevy::input::InputPlugin;
use bevy::prelude::*;
use playbench::prelude::*;

/// Faux jeu sans point d'apparition : le joueur existe dès le démarrage et avance
/// d'1 unité par tick tant que `ArrowRight` est pressée.
fn fake_app(plugin: playbench::PlaybenchPlugin) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin, plugin));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Player, Transform::default()));
    });
    app.add_systems(FixedUpdate, |keys: Res<ButtonInput<KeyCode>>, mut q: Query<&mut Transform, With<Player>>| {
        for mut t in &mut q {
            t.translation.x += f32::from(u8::from(keys.pressed(KeyCode::ArrowRight)));
        }
    });
    app
}

fn update_with_key(app: &mut App, key: Option<KeyCode>, n: usize) {
    for _ in 0..n {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release_all();
        if let Some(k) = key {
            keys.press(k);
        }
        app.update();
    }
}

fn record(path: &std::path::Path) -> String {
    let mut app = fake_app(playbench::PlaybenchPlugin { record: Some(path.into()), ..default() });
    app.finish();
    app.cleanup();
    app.update();
    update_with_key(&mut app, Some(KeyCode::ArrowRight), 3);
    update_with_key(&mut app, None, 1);
    app.world_mut().write_message(AppExit::Success);
    update_with_key(&mut app, None, 1);
    std::fs::read_to_string(path).expect("script écrit à la sortie")
}

#[test]
fn les_touches_pressees_sont_enregistrees_et_rejouees() {
    let script = record(&std::env::temp_dir().join("playbench_record_keys.rhai"));
    assert!(script.contains("press(\"ArrowRight\", 3);"), "{script}");
    let marked = script.replace("// assert(", "assert(");
    let replay = run_script(fake_app(playbench::PlaybenchPlugin::stepped()), "replay", &marked);
    assert!(replay.passed, "{}\n{marked}", replay.summary());
    assert!(!replay.assertions.is_empty(), "position finale vérifiée : {marked}");
}

#[test]
fn sans_point_d_apparition_pas_de_spawn_player() {
    let script = record(&std::env::temp_dir().join("playbench_record_keys_spawn.rhai"));
    assert!(!script.contains("spawn_player"), "{script}");
}
