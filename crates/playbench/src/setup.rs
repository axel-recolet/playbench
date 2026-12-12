//! Branchement d'un jeu en deux lignes : `default_plugins` (sans fenêtre ni GPU
//! en scénario) et `PlaybenchPlugin::from_args` (options de la ligne de commande).

use crate::PlaybenchPlugin;
use bevy::app::PluginGroupBuilder;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::*;
use bevy::render::{RenderPlugin, settings::WgpuSettings};
use bevy::window::ExitCondition;

/// `DefaultPlugins`, ou en mode sans fenêtre : pas de fenêtre, pas de GPU, et les
/// journaux dus à l'absence de rendu masqués. Les assets, sons, UI restent chargés.
pub fn default_plugins(headless: bool) -> PluginGroupBuilder {
    adapt(DefaultPlugins.build(), headless)
}

/// Comme `default_plugins`, mais sur les plugins déjà configurés par le jeu
/// (fenêtre, assets…) : en mode sans fenêtre, écrase fenêtre, rendu et journaux.
pub fn adapt(plugins: impl PluginGroup, headless: bool) -> PluginGroupBuilder {
    let plugins = plugins.build();
    if !headless {
        return plugins;
    }
    let window = WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() };
    let quiet = "bevy_extract=off,bevy_gizmos_render=off,bevy_render=off,bevy_gltf=off";
    plugins
        .set(window)
        .disable::<bevy::winit::WinitPlugin>()
        .set(RenderPlugin { render_creation: WgpuSettings { backends: None, ..default() }.into(), ..default() })
        .set(LogPlugin { level: Level::WARN, filter: quiet.into(), ..default() })
}

impl PlaybenchPlugin {
    /// Lit `--playbench scénario`, `--window` et `--record replay` dans `args`.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Self {
        let args: Vec<String> = args.into_iter().collect();
        let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(Into::into);
        Self { scenario: value("--playbench"), record: value("--record"), window: args.iter().any(|a| a == "--window"), ..default() }
    }

    /// Les plugins du jeu (`DefaultPlugins.set(…)`), sans fenêtre en scénario.
    pub fn plugins(&self, plugins: impl PluginGroup) -> PluginGroupBuilder {
        adapt(plugins, self.headless())
    }

    /// Vrai en scénario sans `--window` : à passer à `default_plugins`.
    pub fn headless(&self) -> bool {
        self.scenario.is_some() && !self.window
    }
}
