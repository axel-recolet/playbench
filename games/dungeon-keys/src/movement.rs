//! Déplacement du joueur en `FixedUpdate` (aucun temps réel).

use crate::actions::Actions;
use crate::level::{Collider, PLAYER_SIZE, Velocity, solid};
use crate::physics::{Aabb, DT, move_and_collide, next_velocity};
use bevy::prelude::*;
use crate::level::StandingOn;
use playbench::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, move_player);
}

pub fn move_player(
    actions: Res<Actions>,
    colliders: Query<(Entity, &Transform, &Collider), Without<Player>>,
    mut players: Query<(&mut Transform, &mut Velocity, &mut StandingOn), With<Player>>,
) {
    let (ids, solids): (Vec<Entity>, Vec<_>) =
        colliders.iter().map(|(e, t, c)| (e, solid(t, c))).unzip();
    for (mut t, mut vel, mut on) in &mut players {
        vel.0 = next_velocity(vel.0, actions.dir(), actions.jump, on.0.is_some());
        let body = Aabb { center: t.translation.truncate(), size: PLAYER_SIZE };
        let moved = move_and_collide(body, vel.0 * DT, &solids);
        t.translation = moved.center.extend(t.translation.z);
        on.0 = moved.ground.map(|i| ids[i]);
        if on.0.is_some() {
            vel.0.y = 0.0;
        }
    }
}
