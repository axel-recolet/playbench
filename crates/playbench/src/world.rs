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
