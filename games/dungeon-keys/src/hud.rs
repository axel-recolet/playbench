//! HUD : textes nommés (`hud/hp`, `hud/room`, `hud/message`), lisibles par
//! `ui_text` dans les scénarios.

use bevy::prelude::*;
use crate::level::Health;
use crate::rooms::InRoom;
use playbench::prelude::*;

/// Texte du HUD mis à jour à partir de l'état du joueur.
#[derive(Component)]
enum HudField {
    Hp,
    Room,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(FixedUpdate, update_hud);
}

fn setup(mut commands: Commands) {
    let column = Node { flex_direction: FlexDirection::Column, ..default() };
    commands.spawn((Name::new("hud"), column)).with_children(|hud| {
        hud.spawn((Name::new("hud/hp"), HudField::Hp, Text::new("")));
        hud.spawn((Name::new("hud/room"), HudField::Room, Text::new("")));
        hud.spawn((Name::new("hud/message"), Text::new("")));
    });
}

fn update_hud(players: Query<(&Health, &InRoom), With<Player>>, mut texts: Query<(&HudField, &mut Text)>) {
    let Some((health, room)) = players.iter().next() else { return };
    for (field, mut text) in &mut texts {
        let value = match field {
            HudField::Hp => format!("PV {}", health.hp),
            HudField::Room => room.0.clone(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
