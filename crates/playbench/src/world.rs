//! Contrat entre Playbench et le jeu : ce que le jeu doit exposer
//! pour que l'API de scénario fonctionne.

use crate::observe::Observable;
use bevy::prelude::*;

/// Marque l'entité joueur (avec un `Transform`).
#[derive(Component, Default, Debug, Observable)]
pub struct Player;

/// Plateforme sur laquelle se tient le joueur (entité nommée via `Name`).
#[derive(Component, Default, Debug, Observable)]
pub struct StandingOn(pub Option<Entity>);

/// Objets portés par le joueur, désignés par nom (ex. `"key_red"`).
#[derive(Component, Default, Debug, Observable)]
pub struct Inventory(pub Vec<String>);

/// Porte, nommée `door_<nom>` (ex. `"door_north"` pour `door("north")`).
#[derive(Component, Debug, Observable)]
pub struct Door {
    pub locked: bool,
}

/// Salle où se trouve le joueur (ex. `"room6"`).
#[derive(Component, Default, Debug, Observable)]
pub struct InRoom(pub String);

/// Points de vie du joueur.
#[derive(Component, Debug, Observable)]
pub struct Health {
    pub hp: i32,
}

/// Case d'une entité sur la grille du jeu (ex. caisse à pousser).
#[derive(Component, Default, Debug, Clone, Copy, PartialEq, Eq, Observable)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

/// Événement du jeu (ex. `death`, `respawn`), copié dans le rapport par Playbench.
#[derive(Message, Debug, Clone)]
pub struct GameEvent {
    pub kind: String,
    pub detail: String,
}

/// Point d'apparition, désigné par son `Name` (ex. `"room1/start"`).
#[derive(Component, Default, Debug)]
pub struct SpawnPoint;

/// Fonction du jeu qui fait apparaître le joueur à une position.
#[derive(Resource)]
pub struct PlayerSpawner(pub fn(&mut World, Vec2));

/// Cherche une entité par son `Name`.
pub fn find_named(world: &mut World, name: &str) -> Option<Entity> {
    let mut q = world.query::<(Entity, &Name)>();
    q.iter(world).find(|(_, n)| n.as_str() == name).map(|(e, _)| e)
}
