//! Couche d'actions : le jeu ne lit que `Actions`, alimentée par le clavier
//! en temps réel, ou par `VirtualInput` en mode pas-à-pas.

use bevy::prelude::*;
use playbench::prelude::*;

/// Actions du joueur pour la frame courante.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct Actions {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub interact: bool,
}

impl Actions {
    /// Direction horizontale : -1, 0 ou 1.
    pub fn dir(&self) -> f32 {
        f32::from(self.right) - f32::from(self.left)
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Actions>().add_systems(PreUpdate, read_actions);
}

fn read_actions(
    mode: Res<TimeMode>,
    virt: Res<VirtualInput>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut actions: ResMut<Actions>,
) {
    *actions = match (*mode, keys) {
        (TimeMode::RealTime, Some(k)) => Actions {
            left: k.pressed(KeyCode::ArrowLeft),
            right: k.pressed(KeyCode::ArrowRight),
            jump: k.pressed(KeyCode::Space),
            interact: k.pressed(KeyCode::KeyE),
        },
        _ => Actions {
            left: virt.is_held("left"),
            right: virt.is_held("right"),
            jump: virt.is_held("jump"),
            interact: virt.is_held("interact"),
        },
    };
}
