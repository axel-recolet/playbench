//! Couche d'actions : le jeu ne lit que `Actions`, alimentée par le clavier
//! en partie humaine, ou par `VirtualInput` en mode pas-à-pas. En enregistrement,
//! les actions clavier sont recopiées dans `VirtualInput` pour Playbench.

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

/// Touches du clavier et nom de l'action correspondante.
const KEYS: [(KeyCode, &str); 4] = [
    (KeyCode::ArrowLeft, "left"),
    (KeyCode::ArrowRight, "right"),
    (KeyCode::Space, "jump"),
    (KeyCode::KeyE, "interact"),
];

fn read_actions(
    mode: Res<TimeMode>,
    mut virt: ResMut<VirtualInput>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut actions: ResMut<Actions>,
) {
    if let Some(k) = keys.filter(|_| mode.reads_keyboard()) {
        let held = KEYS.iter().filter(|(key, _)| k.pressed(*key)).map(|(_, a)| a.to_string());
        let held: Vec<String> = held.collect();
        if *mode == TimeMode::Recording {
            virt.held = held.clone();
        }
        *actions = from_names(&held);
        return;
    }
    *actions = from_names(&virt.held);
}

fn from_names(held: &[String]) -> Actions {
    let is = |a: &str| held.iter().any(|h| h == a);
    Actions { left: is("left"), right: is("right"), jump: is("jump"), interact: is("interact") }
}

