//! Temps déterministe : en mode pas-à-pas, chaque `App::update` avance
//! d'exactement un pas fixe du jeu (`Time<Fixed>`, 64 Hz par défaut dans Bevy),
//! donc d'un tick de `FixedUpdate`.

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// Mode d'exécution du temps.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeMode {
    /// Temps normal (jeu joué par un humain).
    #[default]
    RealTime,
    /// Pas-à-pas : le jeu n'avance que sur demande du scénario.
    Stepped,
    /// Enregistrement : un humain joue au clavier, un tick fixe par frame ; le jeu
    /// recopie ses actions dans `VirtualInput`, que Playbench enregistre.
    Recording,
}

impl TimeMode {
    /// Vrai si le jeu doit lire le clavier (partie humaine, enregistrée ou non).
    pub fn reads_keyboard(self) -> bool {
        self != TimeMode::Stepped
    }
}

/// Mode pas-à-pas ou enregistrement ; le pas est fixé par `match_fixed_step`.
pub(crate) fn enable_stepped(app: &mut App, mode: TimeMode) {
    app.insert_resource(mode);
}

/// Après la construction de l'app (le jeu a pu changer `Time<Fixed>`) : chaque
/// `App::update` avance d'un pas fixe du jeu, sans le remplacer.
pub(crate) fn match_fixed_step(app: &mut App) {
    let world = app.world_mut();
    if world.get_resource::<TimeMode>().is_none_or(|m| *m == TimeMode::RealTime) {
        return;
    }
    let step = world.get_resource::<Time<Fixed>>().map_or(Duration::from_micros(15_625), |t| t.timestep());
    world.insert_resource(TimeUpdateStrategy::ManualDuration(step));
}
