//! API de déplacement vers une cible, inventaire et points de vie (voir docs/api.md).

use crate::api::{PlayerHandle, RhaiResult, hold, player_entity};
use crate::script::Shared;
use crate::world::{Health, Inventory, find_named};
use bevy::prelude::*;
use rhai::Engine;

/// Nombre maximal de frames pour un `walk_to`.
const WALK_BUDGET: u32 = 600;

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("walk_to", move |name: &str| walk_to(&s, name));
    engine.register_fn("has", |p: &mut PlayerHandle, item: &str| has(&p.0, item));
    engine.register_fn("hp", |p: &mut PlayerHandle| hp(&p.0));
}

/// Marche vers l'entité nommée, frame par frame, sur les deux axes à la fois
/// (`left`/`right`, `up`/`down`). Un axe s'arrête quand le joueur atteint ou dépasse
/// la cible, n'y progresse plus (bloqué, ou axe sans action dans ce jeu) ou s'en
/// éloigne (ex. respawn). Fin quand plus aucun axe n'avance, ou si la cible disparaît.
fn walk_to(s: &Shared, name: &str) -> RhaiResult<()> {
    target(s, name)?.ok_or_else(|| format!("walk_to : entité inconnue : {name}"))?;
    let axes = [Axis::X, Axis::Y];
    let mut active = [true, true];
    for _ in 0..WALK_BUDGET {
        let Some(goal) = target(s, name)? else { return Ok(()) };
        let from = player_pos(s)?;
        let actions: Vec<String> = axes
            .iter()
            .zip(&mut active)
            .filter_map(|(axis, on)| {
                *on = *on && axis.of(goal) != axis.of(from);
                on.then(|| axis.action(axis.of(goal) - axis.of(from)).to_string())
            })
            .collect();
        if actions.is_empty() {
            return Ok(());
        }
        hold(s, &actions, 1);
        let to = player_pos(s)?;
        for (axis, on) in axes.iter().zip(&mut active) {
            *on = *on && axis.progressed(axis.of(goal), axis.of(from), axis.of(to));
        }
    }
    Err(format!("walk_to : {name} non atteint en {WALK_BUDGET} frames").into())
}

#[derive(Clone, Copy)]
enum Axis {
    X,
    Y,
}

impl Axis {
    fn of(self, p: Vec2) -> f32 {
        match self {
            Axis::X => p.x,
            Axis::Y => p.y,
        }
    }

    fn action(self, delta: f32) -> &'static str {
        match (self, delta > 0.0) {
            (Axis::X, true) => "right",
            (Axis::X, false) => "left",
            (Axis::Y, true) => "up",
            (Axis::Y, false) => "down",
        }
    }

    /// Vrai si l'axe doit continuer : il a bougé vers la cible sans l'atteindre.
    fn progressed(self, goal: f32, from: f32, to: f32) -> bool {
        let before = goal - from;
        to != from && (goal - to).abs() < before.abs() && (goal - to) * before > 0.0
    }
}

/// Position de l'entité nommée, ou `None` si elle n'existe pas.
fn target(s: &Shared, name: &str) -> RhaiResult<Option<Vec2>> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    Ok(find_named(world, name).and_then(|e| world.get::<Transform>(e)).map(|t| t.translation.truncate()))
}

fn player_pos(s: &Shared) -> RhaiResult<Vec2> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    Ok(world.get::<Transform>(player).map_or(Vec2::ZERO, |t| t.translation.truncate()))
}

fn has(s: &Shared, item: &str) -> RhaiResult<bool> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    Ok(world.get::<Inventory>(player).is_some_and(|inv| inv.0.iter().any(|i| i == item)))
}

fn hp(s: &Shared) -> RhaiResult<i64> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    let health = world.get::<Health>(player).ok_or("le joueur n'a pas de Health")?;
    Ok(health.hp.into())
}
