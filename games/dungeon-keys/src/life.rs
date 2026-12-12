//! Mort et respawn : un piège, des PV à 0 ou une chute sous `FALL_Y` tuent ; le joueur réapparaît au
//! dernier checkpoint touché (au départ, son point d'apparition) avec ses PV.
//! Émet les événements `death`, `respawn` et `checkpoint`.

use crate::level::{Health, PLAYER_SIZE, Velocity};
use crate::physics::Aabb;
use crate::room4::{Invulnerable, hurt_player};
use bevy::prelude::*;
use playbench::prelude::*;

pub const MAX_HP: i32 = 3;
/// Sous cette hauteur, le joueur est tombé dans le vide (les sols sont à y = -10).
pub const FALL_Y: f32 = -300.0;

/// Piège mortel au contact.
#[derive(Component)]
pub struct Hazard {
    pub size: Vec2,
}

/// Checkpoint activé quand le joueur passe sa verticale, à n'importe quelle hauteur
/// (sinon un saut le franchit sans l'activer).
#[derive(Component)]
pub struct Checkpoint {
    pub size: Vec2,
}

/// Point de réapparition courant du joueur.
#[derive(Component, Observable)]
pub struct RespawnAt {
    pub name: String,
    #[observe(skip)]
    pub pos: Vec2,
}

pub fn plugin(app: &mut App) {
    app.observe::<RespawnAt>()
        .add_systems(FixedUpdate, (activate_checkpoints, die_and_respawn).chain().after(hurt_player));
}

fn touches(player: &Transform, t: &Transform, size: Vec2) -> bool {
    let p = Aabb { center: player.translation.truncate(), size: PLAYER_SIZE };
    p.touches(&Aabb { center: t.translation.truncate(), size }, 0.0)
}

fn activate_checkpoints(
    checkpoints: Query<(&Name, &Transform, &Checkpoint)>,
    mut players: Query<(&Transform, &mut RespawnAt), With<Player>>,
    mut out: MessageWriter<GameEvent>,
) {
    for (pt, mut at) in &mut players {
        for (name, t, c) in &checkpoints {
            let crossed = (pt.translation.x - t.translation.x).abs() <= (PLAYER_SIZE.x + c.size.x) / 2.0;
            if crossed && at.name != name.as_str() {
                *at = RespawnAt { name: name.as_str().into(), pos: t.translation.truncate() };
                out.write(GameEvent { kind: "checkpoint".into(), detail: at.name.clone() });
            }
        }
    }
}

type Living<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static mut Transform, &'static mut Health, &'static mut Velocity, &'static RespawnAt),
    With<Player>,
>;

fn die_and_respawn(
    mut commands: Commands,
    hazards: Query<(&Name, &Transform, &Hazard), Without<Player>>,
    mut players: Living,
    mut out: MessageWriter<GameEvent>,
) {
    for (e, mut t, mut hp, mut vel, at) in &mut players {
        let hazard = hazards.iter().find(|(_, ht, h)| touches(&t, ht, h.size));
        let cause = match hazard {
            Some((name, _, _)) => name.as_str().to_owned(),
            None if hp.hp <= 0 => "hp".into(),
            None if t.translation.y < FALL_Y => "fall".into(),
            None => continue,
        };
        out.write(GameEvent { kind: "death".into(), detail: cause });
        t.translation = at.pos.extend(t.translation.z);
        hp.hp = MAX_HP;
        vel.0 = Vec2::ZERO;
        commands.entity(e).remove::<Invulnerable>();
        out.write(GameEvent { kind: "respawn".into(), detail: at.name.clone() });
    }
}
