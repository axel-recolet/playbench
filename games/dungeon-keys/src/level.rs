//! Salle 1 : un sol, une plateforme one-way "B", un point d'apparition.

use crate::life::RespawnAt;
use crate::rooms::InRoom;
use crate::physics::{Aabb, Solid};
use bevy::prelude::*;
use playbench::prelude::*;

pub const PLAYER_SIZE: Vec2 = Vec2::splat(32.0);

/// Obstacle de collision, avec sa taille.
#[derive(Component, Observable)]
pub struct Collider {
    pub size: Vec2,
    pub one_way: bool,
}

/// Vitesse du joueur.
#[derive(Component, Default, Observable)]
pub struct Velocity(pub Vec2);

/// Plateforme sur laquelle se tient le joueur (entité nommée via `Name`).
#[derive(Component, Default, Debug, Observable)]
pub struct StandingOn(pub Option<Entity>);

/// Objets portés par le joueur, désignés par nom (ex. `"key_red"`).
#[derive(Component, Default, Debug, Observable)]
pub struct Inventory(pub Vec<String>);

/// Points de vie du joueur.
#[derive(Component, Debug, Observable)]
pub struct Health {
    pub hp: i32,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(PlayerSpawner(spawn_player))
        .observe::<Inventory>()
        .observe::<Health>()
        .observe::<Collider>()
        .observe::<Velocity>()
        .observe::<StandingOn>()
        .add_systems(Startup, setup)
        .add_systems(PostStartup, spawn_for_human)
        .add_systems(Update, follow_player);
}

/// La caméra suit le joueur horizontalement (affichage seulement, hors logique de jeu).
fn follow_player(
    players: Query<&Transform, With<Player>>,
    mut cams: Query<&mut Transform, (With<Camera2d>, Without<Player>)>,
) {
    let Some(player) = players.iter().next() else { return };
    for mut cam in &mut cams {
        cam.translation.x = player.translation.x;
    }
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    block(&mut commands, "ground", Vec2::new(0.0, -10.0), Vec2::new(2000.0, 20.0), false);
    block(&mut commands, "B", Vec2::new(200.0, 100.0), Vec2::new(160.0, 20.0), true);
    // Mur de bord gauche du niveau, trop haut pour être sauté.
    block(&mut commands, "edge_left", Vec2::new(-1016.0, 200.0), Vec2::new(32.0, 400.0), false);
    commands.spawn((Name::new("room1/start"), SpawnPoint, Transform::from_xyz(0.0, 16.0, 0.0)));
}

pub fn block(commands: &mut Commands, name: &str, at: Vec2, size: Vec2, one_way: bool) {
    commands.spawn((
        Name::new(name.to_owned()),
        Collider { size, one_way },
        Transform::from_translation(at.extend(0.0)),
        Sprite::from_color(Color::srgb(0.4, 0.4, 0.4), size),
    ));
}

/// Partie humaine (enregistrée ou non) : le joueur apparaît seul au départ.
fn spawn_for_human(world: &mut World) {
    if world.resource::<TimeMode>().reads_keyboard() {
        spawn_player(world, Vec2::new(0.0, 16.0));
    }
}

/// Fait apparaître le joueur (appelé par Playbench ou au démarrage du jeu).
pub fn spawn_player(world: &mut World, at: Vec2) {
    let respawn = RespawnAt { name: spawn_name(world, at), pos: at };
    world.spawn((
        respawn,
        Name::new("player"),
        Player,
        StandingOn::default(),
        Inventory::default(),
        Health { hp: 3 },
        InRoom::default(),
        Velocity::default(),
        Transform::from_translation(at.extend(1.0)),
        Sprite::from_color(Color::srgb(0.9, 0.3, 0.2), PLAYER_SIZE),
    ));
}

/// Nom du point d'apparition situé en `at` (`"spawn"` s'il n'y en a pas).
fn spawn_name(world: &mut World, at: Vec2) -> String {
    let mut q = world.query_filtered::<(&Name, &Transform), With<SpawnPoint>>();
    let found = q.iter(world).find(|(_, t)| t.translation.truncate() == at);
    found.map_or("spawn".into(), |(n, _)| n.as_str().into())
}

/// Collider d'une entité sous forme de `Solid`.
pub fn solid(t: &Transform, c: &Collider) -> Solid {
    let aabb = Aabb { center: t.translation.truncate(), size: c.size };
    Solid { aabb, one_way: c.one_way }
}
