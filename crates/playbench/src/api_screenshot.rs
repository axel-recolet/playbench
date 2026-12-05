//! Capture d'écran depuis un scénario (voir docs/api.md). Nécessite le rendu
//! (`--window`). Le runner de scénario ne crée pas de fenêtre : les caméras
//! rendent le temps de la capture dans une image hors écran. Le temps virtuel
//! est en pause pendant la capture : les frames de lecture GPU n'avancent pas le jeu.

use crate::api::RhaiResult;
use crate::script::Shared;
use bevy::prelude::*;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::image::Image;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use rhai::Engine;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Attente maximale de l'image (lecture GPU asynchrone, en temps réel ;
/// le jeu est en pause, ce délai n'affecte pas le déterminisme).
const TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("screenshot", move |path: &str| screenshot(&s, path));
}

fn screenshot(s: &Shared, path: &str) -> RhaiResult<()> {
    let mut s = s.borrow_mut();
    if !s.app.is_plugin_added::<bevy::render::RenderPlugin>() {
        return Err("screenshot : rendu absent, relancer le jeu avec --window".into());
    }
    let _ = std::fs::remove_file(path);
    let world = s.app.world_mut();
    world.resource_mut::<Time<Virtual>>().pause();
    let image = offscreen_image(world);
    let saved = retarget_cameras(world, RenderTarget::Image(ImageRenderTarget::from(image.clone())));
    world.spawn(Screenshot::image(image)).observe(save_to_disk(PathBuf::from(path)));
    let start = Instant::now();
    let captured = loop {
        s.app.update();
        if Path::new(path).exists() || start.elapsed() > TIMEOUT {
            break Path::new(path).exists();
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let world = s.app.world_mut();
    for (camera, target) in saved {
        world.entity_mut(camera).insert(target);
    }
    world.resource_mut::<Time<Virtual>>().unpause();
    s.report.event("screenshot", path);
    if captured { Ok(()) } else { Err(format!("screenshot : image non reçue ({path})").into()) }
}

/// Taille de l'image : 1280×720 (pas de fenêtre réelle en mode scénario).
const SIZE: (u32, u32) = (1280, 720);

fn offscreen_image(world: &mut World) -> Handle<Image> {
    let mut image = Image::new_target_texture(SIZE.0, SIZE.1, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    world.resource_mut::<Assets<Image>>().add(image)
}

/// Fait rendre toutes les caméras dans `target` ; renvoie leurs cibles d'origine.
fn retarget_cameras(world: &mut World, target: RenderTarget) -> Vec<(Entity, RenderTarget)> {
    let mut q = world.query_filtered::<(Entity, &mut RenderTarget), With<Camera>>();
    q.iter_mut(world).map(|(e, mut t)| (e, std::mem::replace(&mut *t, target.clone()))).collect()
}
