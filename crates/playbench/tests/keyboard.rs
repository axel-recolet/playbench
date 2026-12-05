//! Jeux qui lisent le clavier directement (`ButtonInput<KeyCode>`) : une action
//! nommée comme une touche (`"ArrowRight"`) est injectée comme touche pressée.

use bevy::input::InputPlugin;
use bevy::prelude::*;
use playbench::prelude::*;

fn fake_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin, PlaybenchPlugin::stepped()));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Player, Transform::default()));
    });
    app.add_systems(FixedUpdate, |keys: Res<ButtonInput<KeyCode>>, mut q: Query<&mut Transform, With<Player>>| {
        for mut t in &mut q {
            t.translation.x += f32::from(u8::from(keys.pressed(KeyCode::ArrowRight)));
            t.translation.y += f32::from(u8::from(keys.just_pressed(KeyCode::Space)));
        }
    });
    app
}

fn run(code: &str) -> Report {
    run_script(fake_app(), "t.rhai", code)
}

#[test]
fn une_action_nommee_comme_une_touche_presse_la_touche() {
    let r = run(r#"press("ArrowRight", 10); step(5); assert(player().pos().x == 10.0, "10 frames pressée");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn just_pressed_une_seule_fois_par_appui() {
    let r = run(r#"press("Space", 10); step(1); press("Space", 1); assert(player().pos().y == 2.0, "deux appuis");"#);
    assert!(r.passed, "{}", r.summary());
}
