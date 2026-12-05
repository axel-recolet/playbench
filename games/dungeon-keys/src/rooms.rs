//! Zones des salles : tient `InRoom` à jour sur le joueur et émet `room_enter`
//! à chaque changement de salle.

use crate::movement::move_player;
use bevy::prelude::*;
use playbench::prelude::*;

/// Salle où se trouve le joueur (ex. `"room6"`).
#[derive(Component, Default, Debug, Observable)]
pub struct InRoom(pub String);

/// Zone d'une salle, de `min_x` (inclus) à `max_x` (exclu), nommée par son `Name`.
#[derive(Component)]
pub struct RoomZone {
    pub min_x: f32,
    pub max_x: f32,
}

const ZONES: [(&str, f32, f32); 6] = [
    ("room1", -1000.0, 1000.0),
    ("room2", 1000.0, 2050.0),
    ("room3", 2050.0, 2800.0),
    ("room4", 2800.0, 3600.0),
    ("room5", 3600.0, 4300.0),
    ("room6", 4300.0, 4900.0),
];

pub fn plugin(app: &mut App) {
    app.observe::<InRoom>().add_systems(Startup, setup).add_systems(FixedUpdate, update_room.after(move_player));
}

fn setup(mut commands: Commands) {
    for (name, min_x, max_x) in ZONES {
        commands.spawn((Name::new(name), RoomZone { min_x, max_x }));
    }
}

fn update_room(
    zones: Query<(&Name, &RoomZone)>,
    mut players: Query<(&Transform, &mut InRoom), With<Player>>,
    mut out: MessageWriter<GameEvent>,
) {
    for (t, mut room) in &mut players {
        let x = t.translation.x;
        let Some((name, _)) = zones.iter().find(|(_, z)| (z.min_x..z.max_x).contains(&x)) else {
            continue;
        };
        if room.0 != name.as_str() {
            room.0 = name.as_str().into();
            out.write(GameEvent { kind: "room_enter".into(), detail: room.0.clone() });
        }
    }
}
