//! Orchard : second jeu test pour Playbench (vue de dessus, sans gravité).
//! Il valide l'API hors de Dungeon Keys : pas de plateformes, de portes ni de salles.

use bevy::prelude::*;
use playbench::PlaybenchPlugin;
use playbench::prelude::*;
use std::path::PathBuf;

pub mod actions;

/// Déplacement par tick fixe (pas fixe de Bevy : 64 Hz).
const SPEED: f32 = 2.0;
/// Demi-côté du verger : le joueur reste dans [-HALF, HALF]².
const HALF: f32 = 300.0;
/// Distance de cueillette.
const REACH: f32 = 16.0;
/// Fruits du verger : nom et position.
const FRUITS: [(&str, Vec2); 3] =
    [("apple", Vec2::new(0.0, 100.0)), ("pear", Vec2::new(-200.0, -150.0)), ("plum", Vec2::new(250.0, 0.0))];

/// Fruit à cueillir (son nom est dans `Name`).
#[derive(Component, Debug, Observable)]
pub struct Fruit;

/// Fruits cueillis par le joueur, désignés par nom (ex. `"apple"`).
#[derive(Component, Default, Debug, Observable)]
pub struct Inventory(pub Vec<String>);

/// Logique du jeu, indépendante du rendu.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(actions::plugin)
            .insert_resource(PlayerSpawner(spawn_player))
            .observe::<Fruit>()
            .observe::<Inventory>()
            .add_systems(Startup, setup)
            .add_systems(PostStartup, spawn_for_human)
            .add_systems(FixedUpdate, (walk, pick).chain())
            .add_systems(Update, show_score);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((Name::new("start"), SpawnPoint, Transform::default()));
    for (name, at) in FRUITS {
        let sprite = Sprite::from_color(Color::srgb(0.9, 0.3, 0.2), Vec2::splat(12.0));
        commands.spawn((Name::new(name), Fruit, sprite, Transform::from_translation(at.extend(0.0))));
    }
    commands.spawn((Name::new("hud/score"), Text::new("Fruits 0")));
}

fn spawn_player(world: &mut World, at: Vec2) {
    let sprite = Sprite::from_color(Color::srgb(0.3, 0.6, 0.9), Vec2::splat(20.0));
    world.spawn((Name::new("player"), Player, Inventory::default(), sprite, Transform::from_translation(at.extend(1.0))));
}

/// En partie humaine, le joueur apparaît seul ; en scénario, `spawn_player` s'en charge.
fn spawn_for_human(world: &mut World) {
    if *world.resource::<TimeMode>() != TimeMode::Stepped {
        spawn_player(world, Vec2::ZERO);
    }
}

fn walk(actions: Res<actions::Actions>, mut q: Query<&mut Transform, With<Player>>) {
    for mut t in &mut q {
        let p = t.translation.truncate() + actions.dir() * SPEED;
        t.translation = p.clamp(Vec2::splat(-HALF), Vec2::splat(HALF)).extend(t.translation.z);
    }
}

fn pick(
    mut commands: Commands,
    mut players: Query<(&Transform, &mut Inventory), With<Player>>,
    fruits: Query<(Entity, &Name, &Transform), With<Fruit>>,
    mut events: MessageWriter<GameEvent>,
) {
    for (pt, mut inv) in &mut players {
        for (e, name, ft) in &fruits {
            if pt.translation.truncate().distance(ft.translation.truncate()) <= REACH {
                inv.0.push(name.to_string());
                commands.entity(e).despawn();
                events.write(GameEvent { kind: "pick".into(), detail: name.to_string() });
            }
        }
    }
}

fn show_score(players: Query<&Inventory, With<Player>>, mut hud: Query<(&Name, &mut Text)>) {
    let n = players.iter().map(|i| i.0.len()).sum::<usize>();
    for (name, mut text) in &mut hud {
        if name.as_str() == "hud/score" {
            text.0 = format!("Fruits {n}");
        }
    }
}

/// Construit l'application : fenêtrée pour jouer, sans fenêtre pour un scénario.
pub fn app(scenario: Option<PathBuf>, record: Option<PathBuf>, headless: bool) -> App {
    let mut app = App::new();
    if headless {
        app.add_plugins(MinimalPlugins);
    } else {
        app.add_plugins(DefaultPlugins);
    }
    app.add_plugins((PlaybenchPlugin { scenario, record, ..default() }, GamePlugin));
    app
}
