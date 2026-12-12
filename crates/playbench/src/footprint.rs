//! Taille à l'écran d'une entité 2D, sans rendu : base × `Transform::scale`.
//! Base : `Sprite::custom_size`, sinon la case d'atlas, sinon la taille de l'image, sinon 1 × 1 (sprite de
//! couleur) ; pour un `Mesh2d`, son `Aabb` (calculée par Bevy, ou depuis le mesh).

use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::prelude::*;

/// Taille de l'entité dans le monde, ou `None` si elle n'est ni sprite ni mesh 2D.
pub(crate) fn footprint(world: &World, e: Entity) -> Option<Vec2> {
    let scale = world.get::<Transform>(e)?.scale.truncate().abs();
    let base = match world.get::<Sprite>(e) {
        Some(sprite) => sprite_size(world, sprite),
        None => mesh_size(world, e)?,
    };
    Some(base * scale)
}

fn sprite_size(world: &World, sprite: &Sprite) -> Vec2 {
    let cell = || {
        let atlas = sprite.texture_atlas.as_ref()?;
        let rect = world.get_resource::<Assets<TextureAtlasLayout>>()?.get(&atlas.layout)?.textures.get(atlas.index)?;
        Some(rect.size().as_vec2())
    };
    let image = || world.get_resource::<Assets<Image>>()?.get(&sprite.image).map(|i| i.size().as_vec2());
    sprite.custom_size.or_else(cell).or_else(image).unwrap_or(Vec2::ONE)
}

fn mesh_size(world: &World, e: Entity) -> Option<Vec2> {
    if let Some(aabb) = world.get::<Aabb>(e) {
        return Some(aabb.half_extents.truncate() * 2.0);
    }
    let mesh = world.get_resource::<Assets<Mesh>>()?.get(&world.get::<Mesh2d>(e)?.0)?;
    mesh.get_aabb().map(|aabb| aabb.half_extents.truncate() * 2.0)
}
