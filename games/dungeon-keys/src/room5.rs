//! Salle 5 : deux rangées de pics mortels, un checkpoint entre les deux.

use crate::level::block;
use crate::life::{Checkpoint, Hazard};
use bevy::prelude::*;
use playbench::prelude::*;

const SPIKES_SIZE: Vec2 = Vec2::new(64.0, 16.0);
const CHECKPOINT_SIZE: Vec2 = Vec2::new(16.0, 64.0);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup);
}

fn setup(mut commands: Commands) {
    // Sol continu depuis la salle 4 (x = 3600).
    block(&mut commands, "room5/ground", Vec2::new(3950.0, -10.0), Vec2::new(700.0, 20.0), false);
    commands.spawn((Name::new("room5/start"), SpawnPoint, Transform::from_xyz(3750.0, 16.0, 0.0)));
    for (name, x) in [("spikes", 3900.0), ("spikes_2", 4200.0)] {
        commands.spawn((
            Name::new(name),
            Hazard { size: SPIKES_SIZE },
            Transform::from_xyz(x, 8.0, 0.0),
            Sprite::from_color(Color::srgb(0.8, 0.8, 0.9), SPIKES_SIZE),
        ));
    }
    commands.spawn((
        Name::new("checkpoint_mid"),
        Checkpoint { size: CHECKPOINT_SIZE },
        Transform::from_xyz(4050.0, 16.0, 0.0),
        Sprite::from_color(Color::srgb(0.2, 0.8, 0.3), CHECKPOINT_SIZE),
    ));
}
