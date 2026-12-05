//! Salle 4 : un ennemi patrouille entre deux bornes. Son contact coûte 1 PV,
//! puis le joueur est invulnérable `INVULNERABLE_FRAMES` frames.

use crate::level::{Collider, Health, PLAYER_SIZE, block};
use crate::movement::move_player;
use crate::physics::Aabb;
use bevy::prelude::*;
use playbench::prelude::*;

const ENEMY_SIZE: Vec2 = Vec2::splat(32.0);
const INVULNERABLE_FRAMES: u32 = 60;

/// Patrouille horizontale entre `left` et `right`, à `speed` px par frame.
#[derive(Component, Observable)]
pub struct Patrol {
    #[observe(skip)]
    pub left: f32,
    #[observe(skip)]
    pub right: f32,
    #[observe(skip)]
    pub speed: f32,
    pub dir: f32,
}

/// Frames d'invulnérabilité restantes après un coup.
#[derive(Component, Observable)]
pub struct Invulnerable(pub u32);

pub fn plugin(app: &mut App) {
    app.observe::<Patrol>()
        .observe::<Invulnerable>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, (patrol, hurt_player, tick_invulnerable).chain().after(move_player));
}

fn setup(mut commands: Commands) {
    // Sol continu de la salle 3 à la salle 5 (x de 2800 à 3600).
    block(&mut commands, "room4/ground", Vec2::new(3200.0, -10.0), Vec2::new(800.0, 20.0), false);
    commands.spawn((Name::new("room4/start"), SpawnPoint, Transform::from_xyz(3200.0, 16.0, 0.0)));
    commands.spawn((
        Name::new("enemy"),
        Patrol { left: 3000.0, right: 3400.0, speed: 2.0, dir: -1.0 },
        Transform::from_xyz(3400.0, 16.0, 0.0),
        Sprite::from_color(Color::srgb(0.6, 0.1, 0.6), ENEMY_SIZE),
    ));
}

type Obstacles<'w, 's> = Query<'w, 's, (&'static Transform, &'static Collider), (Without<Patrol>, Without<Player>)>;

/// Avance entre les bornes ; fait demi-tour aux bornes ou contre un obstacle (caisse, mur).
fn patrol(mut q: Query<(&mut Patrol, &mut Transform)>, obstacles: Obstacles) {
    for (mut p, mut t) in &mut q {
        let from = t.translation.x;
        t.translation.x += p.dir * p.speed;
        if blocked(&t, &obstacles) {
            t.translation.x = from;
            p.dir = -p.dir;
        } else if t.translation.x <= p.left || t.translation.x >= p.right {
            t.translation.x = t.translation.x.clamp(p.left, p.right);
            p.dir = -p.dir;
        }
    }
}

/// L'ennemi chevauche un obstacle (un simple contact, comme avec le sol, ne compte pas).
fn blocked(t: &Transform, obstacles: &Obstacles) -> bool {
    let body = Aabb { center: t.translation.truncate(), size: ENEMY_SIZE };
    obstacles.iter().any(|(ot, c)| body.touches(&Aabb { center: ot.translation.truncate(), size: c.size }, -0.01))
}

/// Joueurs qui peuvent être touchés (pas invulnérables).
type Vulnerable<'w, 's> =
    Query<'w, 's, (Entity, &'static Transform, &'static mut Health), (With<Player>, Without<Invulnerable>)>;

pub fn hurt_player(
    mut commands: Commands,
    enemies: Query<&Transform, (With<Patrol>, Without<Player>)>,
    mut players: Vulnerable,
) {
    for (e, pt, mut health) in &mut players {
        let body = Aabb { center: pt.translation.truncate(), size: PLAYER_SIZE };
        let hit = enemies.iter().any(|t| {
            body.touches(&Aabb { center: t.translation.truncate(), size: ENEMY_SIZE }, 0.0)
        });
        if hit {
            health.hp -= 1;
            commands.entity(e).insert(Invulnerable(INVULNERABLE_FRAMES));
        }
    }
}

fn tick_invulnerable(mut commands: Commands, mut q: Query<(Entity, &mut Invulnerable)>) {
    for (e, mut inv) in &mut q {
        inv.0 = inv.0.saturating_sub(1);
        if inv.0 == 0 {
            commands.entity(e).remove::<Invulnerable>();
        }
    }
}
