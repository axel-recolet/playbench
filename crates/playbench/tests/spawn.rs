//! `spawn_player` appelé deux fois : un seul joueur, au dernier point demandé.

use bevy::prelude::*;
use playbench::prelude::*;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()));
    app.insert_resource(PlayerSpawner(|world, at| {
        world.spawn((Player, Transform::from_translation(at.extend(0.0))));
    }));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Name::new("a"), SpawnPoint, Transform::default()));
        c.spawn((Name::new("b"), SpawnPoint, Transform::from_xyz(50.0, 0.0, 0.0)));
    });
    app
}

#[test]
fn second_spawn_player_remplace_le_premier() {
    let code = r#"spawn_player("a"); spawn_player("b");
        assert(entities_with("Player").len() == 1, "un seul joueur");
        assert(player().pos().x == 50.0, "au dernier point");"#;
    let r = playbench::run_script(app(), "double", code);
    assert!(r.passed, "{}", r.summary());
}
