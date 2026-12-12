//! Dungeon Keys : jeu test 2D pour Playbench (bibliothèque testable).

use bevy::prelude::*;
use playbench::PlaybenchPlugin;
use std::path::PathBuf;

pub mod actions;
pub mod hud;
pub mod level;
pub mod life;
pub mod movement;
pub mod physics;
pub mod room2;
pub mod room3;
pub mod room4;
pub mod room5;
pub mod room6;
pub mod rooms;

/// Logique du jeu, indépendante du rendu.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // Pas fixe du jeu (`physics::DT`), respecté par Playbench.
        app.insert_resource(Time::<Fixed>::from_seconds(physics::DT.into()))
            .add_plugins((actions::plugin, level::plugin, movement::plugin, life::plugin, rooms::plugin, hud::plugin))
            .add_plugins((room2::plugin, room3::plugin, room4::plugin, room5::plugin, room6::plugin));
    }
}

/// Construit l'application : fenêtrée pour jouer (et éventuellement enregistrer
/// la partie dans `record`), sans fenêtre pour un scénario.
pub fn app(scenario: Option<PathBuf>, record: Option<PathBuf>, headless: bool) -> App {
    let mut app = App::new();
    if headless {
        app.add_plugins(MinimalPlugins);
    } else {
        app.add_plugins(DefaultPlugins);
    }
    app.add_plugins((PlaybenchPlugin { scenario, record, ..default() }, GamePlugin));
    app
}
