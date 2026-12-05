//! La caméra suit le joueur horizontalement (sinon il sort de l'écran salle 1).

use bevy::prelude::*;
use dungeon_keys::GamePlugin;
use playbench::prelude::*;

#[test]
fn la_camera_suit_le_joueur_en_x() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped(), GamePlugin));
    app.finish();
    app.cleanup();
    app.update();
    let spawner = app.world().resource::<PlayerSpawner>().0;
    spawner(app.world_mut(), Vec2::new(1500.0, 16.0));
    app.update();
    let world = app.world_mut();
    let cam = world
        .query_filtered::<&Transform, With<Camera2d>>()
        .single(world)
        .unwrap()
        .translation;
    let player = world
        .query_filtered::<&Transform, With<Player>>()
        .single(world)
        .unwrap()
        .translation;
    assert_eq!(cam.x, player.x);
}
