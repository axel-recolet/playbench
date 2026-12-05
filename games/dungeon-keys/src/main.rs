//! Dungeon Keys : jeu test 2D pour Playbench.

use bevy::prelude::*;
use playbench::PlaybenchPlugin;

fn main() {
    // `--playbench chemin.rhai` lance un scénario.
    let args: Vec<String> = std::env::args().collect();
    let scenario = args
        .iter()
        .position(|a| a == "--playbench")
        .and_then(|i| args.get(i + 1))
        .map(Into::into);

    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(PlaybenchPlugin { scenario })
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    // TODO : joueur, salles, clés, portes, caisses, pièges, ennemi.
}
