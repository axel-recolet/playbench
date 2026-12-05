//! Tomber sous le niveau tue et fait réapparaître (le niveau n'a plus de trou :
//! le joueur est placé directement dans le vide).

use bevy::prelude::*;
use dungeon_keys::GamePlugin;
use playbench::prelude::*;

#[test]
fn tomber_dans_le_vide_tue_et_fait_reapparaitre() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped(), GamePlugin));
    app.finish();
    app.cleanup();
    app.update();
    let spawner = app.world().resource::<PlayerSpawner>().0;
    spawner(app.world_mut(), Vec2::new(0.0, 16.0)); // room1/start
    let world = app.world_mut();
    let mut player = world.query_filtered::<&mut Transform, With<Player>>().single_mut(world).unwrap();
    player.translation.y = -290.0; // téléporté dans le vide
    for _ in 0..60 {
        app.update();
    }
    let world = app.world_mut();
    let y = world.query_filtered::<&Transform, With<Player>>().single(world).unwrap().translation.y;
    assert!(y > 0.0, "réapparu sur le sol : y = {y}");
}
