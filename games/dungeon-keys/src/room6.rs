//! Salle 6 : prolonge la salle 5 ; un levier actionné avec `interact` termine
//! le niveau (événement `victory`, message « Gagné ! » dans le HUD).

use crate::actions::Actions;
use crate::level::{PLAYER_SIZE, block};
use crate::movement::move_player;
use crate::physics::Aabb;
use bevy::prelude::*;
use playbench::prelude::*;

const LEVER_SIZE: Vec2 = Vec2::new(16.0, 48.0);

/// Levier, actionnable une seule fois.
#[derive(Component, Default, Observable)]
pub struct Lever {
    pub on: bool,
}

pub fn plugin(app: &mut App) {
    app.observe::<Lever>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, pull_lever.after(move_player));
}

fn setup(mut commands: Commands) {
    block(&mut commands, "room6/ground", Vec2::new(4600.0, -10.0), Vec2::new(600.0, 20.0), false);
    // Mur de bord droit du niveau, trop haut pour être sauté.
    block(&mut commands, "edge_right", Vec2::new(4916.0, 200.0), Vec2::new(32.0, 400.0), false);
    commands.spawn((
        Name::new("lever"),
        Lever::default(),
        Transform::from_xyz(4700.0, 24.0, 0.0),
        Sprite::from_color(Color::srgb(0.9, 0.8, 0.2), LEVER_SIZE),
    ));
}

fn pull_lever(
    actions: Res<Actions>,
    players: Query<&Transform, With<Player>>,
    mut levers: Query<(&Name, &Transform, &mut Lever)>,
    mut texts: Query<(&Name, &mut Text)>,
    mut out: MessageWriter<GameEvent>,
) {
    if !actions.interact {
        return;
    }
    for pt in &players {
        let body = Aabb { center: pt.translation.truncate(), size: PLAYER_SIZE };
        for (name, t, mut lever) in &mut levers {
            let lever_box = Aabb { center: t.translation.truncate(), size: LEVER_SIZE };
            if !lever.on && body.touches(&lever_box, 0.0) {
                lever.on = true;
                out.write(GameEvent { kind: "victory".into(), detail: name.as_str().into() });
                show_message(&mut texts, "Gagné !");
            }
        }
    }
}

fn show_message(texts: &mut Query<(&Name, &mut Text)>, message: &str) {
    for (name, mut text) in texts.iter_mut() {
        if name.as_str() == "hud/message" {
            text.0 = message.into();
        }
    }
}
