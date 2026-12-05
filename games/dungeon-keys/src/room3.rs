//! Salle 3 : caisses à pousser sur une grille de cases de 32 px. Pousser une
//! caisse `PUSH_FRAMES` frames d'affilée l'avance d'une case, si celle-ci est libre.

use crate::actions::Actions;
use crate::level::{Collider, PLAYER_SIZE, block};
use crate::movement::move_player;
use crate::physics::Aabb;
use bevy::prelude::*;
use playbench::prelude::*;

const TILE: f32 = 32.0;
const ORIGIN_X: f32 = 2100.0;
const PUSH_FRAMES: u32 = 8;

/// Caisse poussable ; compte les frames de poussée consécutives.
#[derive(Component, Default, Observable)]
pub struct Crate {
    #[observe(skip)]
    pushed: u32,
}

pub fn plugin(app: &mut App) {
    app.observe::<Crate>().add_systems(Startup, setup).add_systems(FixedUpdate, push_crates.after(move_player));
}

/// Centre d'une case.
fn center(c: Cell) -> Vec2 {
    Vec2::new(ORIGIN_X + TILE * c.x as f32 + TILE / 2.0, TILE * c.y as f32 + TILE / 2.0)
}

fn setup(mut commands: Commands) {
    // Sol continu jusqu'à la salle 4 (x = 2800).
    block(&mut commands, "room3/ground", Vec2::new(2450.0, -10.0), Vec2::new(700.0, 20.0), false);
    // Mur bas : il bloque les caisses mais se franchit d'un saut (~133 px).
    let wall = Vec2::new(TILE, 2.0 * TILE);
    block(&mut commands, "room3/wall", Vec2::new(center(Cell { x: 0, y: 0 }).x, TILE), wall, false);
    // Muret à droite : garde les caisses dans la salle, le joueur le saute.
    block(&mut commands, "room3/stopper", Vec2::new(center(Cell { x: 20, y: 0 }).x, TILE), wall, false);
    let start = center(Cell { x: 3, y: 0 });
    commands.spawn((Name::new("room3/start"), SpawnPoint, Transform::from_translation(start.extend(0.0))));
    for (name, x) in [("crate_b", 1), ("crate_a", 6)] {
        spawn_crate(&mut commands, name, Cell { x, y: 0 });
    }
}

fn spawn_crate(commands: &mut Commands, name: &str, cell: Cell) {
    commands.spawn((
        Name::new(name.to_owned()),
        Crate::default(),
        cell,
        Collider { size: Vec2::splat(TILE), one_way: false },
        Transform::from_translation(center(cell).extend(0.0)),
        Sprite::from_color(Color::srgb(0.6, 0.45, 0.2), Vec2::splat(TILE)),
    ));
}

type Walls<'w, 's> = Query<'w, 's, (&'static Transform, &'static Collider), (Without<Crate>, Without<Player>)>;

fn push_crates(
    actions: Res<Actions>,
    players: Query<&Transform, With<Player>>,
    mut crates: Query<(&mut Crate, &mut Cell, &mut Transform), Without<Player>>,
    walls: Walls,
) {
    let dir = actions.dir() as i32;
    let mut occupied: Vec<Cell> = crates.iter().map(|(_, c, _)| *c).collect();
    for (mut cr, mut cell, mut t) in &mut crates {
        let pushing = players.iter().any(|p| is_pushing(p, &t, dir));
        cr.pushed = if pushing { cr.pushed + 1 } else { 0 };
        if cr.pushed < PUSH_FRAMES {
            continue;
        }
        cr.pushed = 0;
        let next = Cell { x: cell.x + dir, y: cell.y };
        if is_free(next, &occupied, &walls) {
            occupied.retain(|c| c != &*cell);
            occupied.push(next);
            *cell = next;
            t.translation = center(next).extend(t.translation.z);
        }
    }
}

/// Le joueur touche la caisse et avance vers elle.
fn is_pushing(player: &Transform, crate_t: &Transform, dir: i32) -> bool {
    let p = Aabb { center: player.translation.truncate(), size: PLAYER_SIZE };
    let c = Aabb { center: crate_t.translation.truncate(), size: Vec2::splat(TILE) };
    let toward = (c.center.x - p.center.x).signum() as i32 == dir;
    dir != 0 && toward && p.touches(&c, 1.0)
}

/// Case libre : ni caisse, ni mur qui la recouvre.
fn is_free(cell: Cell, occupied: &[Cell], walls: &Walls) -> bool {
    let probe = Aabb { center: center(cell), size: Vec2::splat(TILE - 2.0) };
    let wall_hit = walls.iter().any(|(t, c)| {
        let w = Aabb { center: t.translation.truncate(), size: c.size };
        probe.touches(&w, -0.01)
    });
    !occupied.contains(&cell) && !wall_hit
}
