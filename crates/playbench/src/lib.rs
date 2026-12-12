//! Playbench : banc de playtest déterministe pour agents IA.

use bevy::prelude::*;
use std::path::PathBuf;

extern crate self as playbench;

mod api;
mod api_ascii;
mod api_entity;
mod api_events;
mod api_explore;
mod api_invariant;
mod api_room;
mod api_screenshot;
mod api_time;
pub mod ascii;
mod explore;
mod footprint;
pub mod input;
pub mod keyboard;
pub mod observe;
pub mod record;
pub mod report;
mod recorder;
mod script;
mod setup;
pub mod time;
pub mod world;

pub use script::run_script;
pub use setup::{adapt, default_plugins};
/// Réexporté pour le code généré par `#[derive(Observable)]`.
pub use rhai;

pub mod prelude {
    pub use crate::input::VirtualInput;
    pub use crate::observe::{Observable, ObserveAppExt, snapshot};
    pub use crate::report::Report;
    pub use crate::run_script;
    pub use crate::time::TimeMode;
    pub use crate::world::{Cell, GameEvent, Player, PlayerSpawner, SpawnPoint};
    pub use crate::PlaybenchPlugin;
}

/// Plugin principal.
#[derive(Default)]
pub struct PlaybenchPlugin {
    /// Scénario Rhai à exécuter (remplace la boucle du jeu).
    pub scenario: Option<PathBuf>,
    /// Temps pas-à-pas même sans scénario (tests).
    pub stepped: bool,
    /// Enregistre la partie humaine et écrit le script de replay ici à la sortie.
    pub record: Option<PathBuf>,
    /// Scénario affiché dans une fenêtre (`--window`).
    pub window: bool,
}

impl PlaybenchPlugin {
    /// Temps pas-à-pas, sans runner de scénario : pour les tests.
    pub fn stepped() -> Self {
        Self { stepped: true, ..default() }
    }
}

impl Plugin for PlaybenchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<input::VirtualInput>().add_message::<world::GameEvent>();
        observe::ObserveAppExt::observe::<world::Player>(app);
        observe::ObserveAppExt::observe::<world::Cell>(app);
        observe::ObserveAppExt::observe::<world::SpawnPoint>(app);
        if let Some(path) = self.record.clone() {
            time::enable_stepped(app, time::TimeMode::Recording);
            recorder::plugin(app, path);
        } else if self.stepped || self.scenario.is_some() {
            time::enable_stepped(app, time::TimeMode::Stepped);
            keyboard::plugin(app);
        } else {
            app.init_resource::<time::TimeMode>();
        }
        if let Some(path) = self.scenario.clone() {
            app.set_runner(move |app| script::run_file(app, &path));
        }
    }

    fn finish(&self, app: &mut App) {
        time::match_fixed_step(app);
    }
}
