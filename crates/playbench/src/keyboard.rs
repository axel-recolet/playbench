//! Jeux qui lisent le clavier directement : une action de `VirtualInput` nommée
//! comme une variante de `KeyCode` (ex. `"ArrowLeft"`, `"Space"`, `"KeyA"`) est
//! pressée dans `ButtonInput<KeyCode>` tant qu'elle est tenue (mode pas-à-pas).

use crate::input::VirtualInput;
use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::reflect::FromReflect;
use bevy::reflect::enums::{DynamicEnum, DynamicVariant};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, inject.after(InputSystems).run_if(resource_exists::<ButtonInput<KeyCode>>));
}

/// Touche nommée `name`, si c'est une variante simple de `KeyCode`.
pub fn key_code(name: &str) -> Option<KeyCode> {
    KeyCode::from_reflect(&DynamicEnum::new(name, DynamicVariant::Unit))
}

/// Presse les touches nouvellement tenues, relâche celles qui ne le sont plus.
fn inject(input: Res<VirtualInput>, mut keys: ResMut<ButtonInput<KeyCode>>, mut prev: Local<Vec<KeyCode>>) {
    let held: Vec<KeyCode> = input.held.iter().filter_map(|a| key_code(a)).collect();
    for k in prev.iter().filter(|k| !held.contains(k)) {
        keys.release(*k);
    }
    for k in held.iter().filter(|k| !prev.contains(k)) {
        keys.press(*k);
    }
    *prev = held;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noms_de_touches() {
        assert_eq!(key_code("ArrowLeft"), Some(KeyCode::ArrowLeft));
        assert_eq!(key_code("KeyA"), Some(KeyCode::KeyA));
        assert_eq!(key_code("right"), None, "action abstraite, pas une touche");
    }
}
