//! L'ennemi de la salle 4 fait demi-tour contre un obstacle au lieu de le traverser.

use bevy::prelude::*;
use dungeon_keys::GamePlugin;
use dungeon_keys::level::Collider;
use playbench::prelude::*;

#[test]
fn l_ennemi_fait_demi_tour_contre_une_caisse() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped(), GamePlugin));
    app.finish();
    app.cleanup();
    app.update();
    // Obstacle de 32 px sur le trajet de l'ennemi (qui part de x = 3400 vers la gauche).
    let size = Vec2::splat(32.0);
    app.world_mut().spawn((Collider { size, one_way: false }, Transform::from_xyz(3300.0, 16.0, 0.0)));
    let mut min_x = f32::MAX;
    for _ in 0..300 {
        app.update();
        let world = app.world_mut();
        let e = world.query::<(&Name, &Transform)>().iter(world).find(|(n, _)| n.as_str() == "enemy");
        min_x = min_x.min(e.unwrap().1.translation.x);
    }
    assert!(min_x >= 3332.0, "l'ennemi a traversé l'obstacle : x min = {min_x}");
}
