//! Actions du joueur : clavier en partie humaine, `VirtualInput` en scénario.

use bevy::prelude::*;
use playbench::prelude::*;

/// Directions maintenues pour la frame courante.
#[derive(Resource, Default, Debug)]
pub struct Actions {
    pub held: Vec<String>,
}

impl Actions {
    /// Direction de déplacement (composantes -1, 0 ou 1, non normalisée).
    pub fn dir(&self) -> Vec2 {
        let is = |a: &str| f32::from(self.held.iter().any(|h| h == a));
        Vec2::new(is("right") - is("left"), is("up") - is("down"))
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Actions>().add_systems(PreUpdate, read_actions);
}

const KEYS: [(KeyCode, &str); 4] =
    [(KeyCode::ArrowLeft, "left"), (KeyCode::ArrowRight, "right"), (KeyCode::ArrowUp, "up"), (KeyCode::ArrowDown, "down")];

fn read_actions(
    mode: Res<TimeMode>,
    mut virt: ResMut<VirtualInput>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut actions: ResMut<Actions>,
) {
    if let Some(k) = keys.filter(|_| mode.reads_keyboard()) {
        let held: Vec<String> = KEYS.iter().filter(|(key, _)| k.pressed(*key)).map(|(_, a)| a.to_string()).collect();
        if *mode == TimeMode::Recording {
            virt.held = held.clone();
        }
        actions.held = held;
        return;
    }
    actions.held = virt.held.clone();
}
