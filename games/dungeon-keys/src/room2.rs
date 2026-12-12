//! Salle 2 : la clé rouge ouvre la porte nord. Clé ramassée au contact ;
//! la porte verrouillée est un mur, qui s'ouvre au contact si l'on a la clé.

use crate::level::{Collider, Inventory, PLAYER_SIZE, block};
use crate::movement::move_player;
use crate::physics::Aabb;
use bevy::prelude::*;
use playbench::prelude::*;

const KEY_SIZE: Vec2 = Vec2::splat(16.0);
// Plus haute que le saut (~140 px aux pieds) : on ne la franchit pas sans la clé.
const DOOR_SIZE: Vec2 = Vec2::new(20.0, 180.0);

/// Objet ramassable ; il entre dans l'inventaire sous son `Name`.
#[derive(Component)]
pub struct Key;

/// Porte, nommée `door_<nom>` (ex. `"door_north"`).
#[derive(Component, Debug, Observable)]
pub struct Door {
    pub locked: bool,
}

/// Clé nécessaire pour ouvrir la porte.
#[derive(Component)]
pub struct Lock(pub String);

pub fn plugin(app: &mut App) {
    app.observe::<Door>().add_systems(Startup, setup)
        .add_systems(FixedUpdate, (pick_up_keys, open_doors).after(move_player));
}

fn setup(mut commands: Commands) {
    // Le sol va jusqu'à la salle 3 (x = 2100) : on y passe à pied.
    block(&mut commands, "room2/ground", Vec2::new(1550.0, -10.0), Vec2::new(1100.0, 20.0), false);
    for (name, x) in [("room2/start", 1100.0), ("room2/key_side", 1300.0)] {
        commands.spawn((Name::new(name), SpawnPoint, Transform::from_xyz(x, 16.0, 0.0)));
    }
    commands.spawn((
        Name::new("key_red"),
        Key,
        Transform::from_xyz(1250.0, 16.0, 0.0),
        Sprite::from_color(Color::srgb(0.9, 0.1, 0.1), KEY_SIZE),
    ));
    commands.spawn((
        Name::new("door_north"),
        Door { locked: true },
        Lock("key_red".into()),
        Collider { size: DOOR_SIZE, one_way: false },
        Transform::from_xyz(1450.0, 90.0, 0.0),
        Sprite::from_color(Color::srgb(0.5, 0.3, 0.1), DOOR_SIZE),
    ));
}

fn body(t: &Transform, size: Vec2) -> Aabb {
    Aabb { center: t.translation.truncate(), size }
}

/// Ramasse toute clé qui chevauche le joueur.
fn pick_up_keys(
    mut commands: Commands,
    keys: Query<(Entity, &Name, &Transform), With<Key>>,
    mut players: Query<(&Transform, &mut Inventory), With<Player>>,
) {
    for (pt, mut inv) in &mut players {
        for (e, name, kt) in &keys {
            if body(pt, PLAYER_SIZE).touches(&body(kt, KEY_SIZE), 0.0) {
                inv.0.push(name.as_str().into());
                commands.entity(e).despawn();
            }
        }
    }
}

/// Ouvre une porte verrouillée touchée par un joueur qui a la clé.
fn open_doors(
    mut commands: Commands,
    mut doors: Query<(Entity, &mut Door, &Lock, &Transform, &mut Sprite)>,
    players: Query<(&Transform, &Inventory), With<Player>>,
) {
    for (pt, inv) in &players {
        for (e, mut door, lock, dt, mut sprite) in &mut doors {
            let touching = body(pt, PLAYER_SIZE).touches(&body(dt, DOOR_SIZE), 1.0);
            if door.locked && touching && inv.0.contains(&lock.0) {
                door.locked = false;
                sprite.color = sprite.color.with_alpha(0.3);
                commands.entity(e).remove::<Collider>();
            }
        }
    }
}
