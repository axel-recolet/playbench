//! Playbench : banc de playtest déterministe pour agents IA.

use bevy::prelude::*;

pub mod report;

/// Mode d'exécution du temps.
#[derive(Resource, Default, Debug)]
pub enum TimeMode {
    /// Temps normal (jeu joué par un humain).
    #[default]
    RealTime,
    /// Pas-à-pas : le jeu n'avance que sur demande du scénario.
    Stepped { pending_frames: u32 },
}

/// Entrées virtuelles injectées par un scénario.
#[derive(Resource, Default, Debug)]
pub struct VirtualInput {
    pub held: Vec<String>,
}

/// Plugin principal.
pub struct PlaybenchPlugin {
    /// Scénario Rhai à exécuter au démarrage (optionnel).
    pub scenario: Option<std::path::PathBuf>,
}

impl Plugin for PlaybenchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TimeMode>()
            .init_resource::<VirtualInput>()
            .init_resource::<report::Report>();
        // TODO étape 1 : fixer le pas de temps et gérer TimeMode::Stepped.
        // TODO étape 2 : charger le scénario Rhai et l'exécuter dans un système dédié.
    }
}
