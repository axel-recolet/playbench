//! Temps déterministe : en mode pas-à-pas, chaque `App::update` avance
//! d'exactement un pas fixe, donc d'un tick de `FixedUpdate`.

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// Durée d'une frame de scénario (60 Hz).
pub const FRAME: Duration = Duration::from_nanos(16_666_667);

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

/// Un tick fixe par `App::update`, dans le mode donné.
pub(crate) fn enable_stepped(app: &mut App, mode: TimeMode) {
    app.insert_resource(mode)
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Time::<Fixed>::from_duration(FRAME));
}
