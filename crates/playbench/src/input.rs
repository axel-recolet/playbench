//! Entrées virtuelles injectées par un scénario.

use bevy::prelude::*;

/// Actions maintenues par le scénario (ex. `"right"`, `"jump"`).
#[derive(Resource, Default, Debug)]
pub struct VirtualInput {
    pub held: Vec<String>,
}

impl VirtualInput {
    pub fn is_held(&self, action: &str) -> bool {
        self.held.iter().any(|a| a == action)
    }
}
