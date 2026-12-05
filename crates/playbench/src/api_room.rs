//! API de salle : déplacement vers une cible, inventaire, portes (voir docs/api.md).

use crate::api::{PlayerHandle, RhaiResult, player_entity, press};
use crate::script::Shared;
use crate::world::{Door, Health, InRoom, Inventory, find_named};
use bevy::prelude::*;
use rhai::Engine;

/// Nombre maximal de frames pour un `walk_to`.
const WALK_BUDGET: u32 = 600;

/// Poignée Rhai vers une porte (entité `door_<nom>`).
#[derive(Clone)]
struct DoorHandle(Shared, String);

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("walk_to", move |name: &str| walk_to(&s, name));
    engine.register_fn("has", |p: &mut PlayerHandle, item: &str| has(&p.0, item));
    engine.register_fn("hp", |p: &mut PlayerHandle| hp(&p.0));
    engine.register_fn("room", |p: &mut PlayerHandle| room(&p.0));
    let s = session.clone();
    engine.register_type_with_name::<DoorHandle>("Door");
    engine.register_fn("door", move |name: &str| DoorHandle(s.clone(), format!("door_{name}")));
    engine.register_fn("locked", |d: &mut DoorHandle| locked(&d.0, &d.1));
}

/// Marche horizontalement vers l'entité nommée, frame par frame. S'arrête quand
/// le joueur atteint ou dépasse la cible, est bloqué, s'en éloigne (ex. respawn),
/// ou que la cible disparaît.
fn walk_to(s: &Shared, name: &str) -> RhaiResult<()> {
    target_x(s, name)?.ok_or_else(|| format!("walk_to : entité inconnue : {name}"))?;
    for _ in 0..WALK_BUDGET {
        let Some(target) = target_x(s, name)? else { return Ok(()) };
        let x = player_x(s)?;
        let dx = target - x;
        if dx == 0.0 {
            return Ok(());
        }
        press(s, if dx > 0.0 { "right" } else { "left" }, 1);
        let nx = player_x(s)?;
        let away = (target - nx).abs() > dx.abs();
        if nx == x || away || (target - nx) * dx <= 0.0 {
            return Ok(());
        }
    }
    Err(format!("walk_to : {name} non atteint en {WALK_BUDGET} frames").into())
}

/// Abscisse de l'entité nommée, ou `None` si elle n'existe pas.
fn target_x(s: &Shared, name: &str) -> RhaiResult<Option<f32>> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    Ok(find_named(world, name).and_then(|e| world.get::<Transform>(e)).map(|t| t.translation.x))
}

fn player_x(s: &Shared) -> RhaiResult<f32> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    Ok(world.get::<Transform>(player).map_or(0.0, |t| t.translation.x))
}

fn has(s: &Shared, item: &str) -> RhaiResult<bool> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    Ok(world.get::<Inventory>(player).is_some_and(|inv| inv.0.iter().any(|i| i == item)))
}

fn locked(s: &Shared, name: &str) -> RhaiResult<bool> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let door = find_named(world, name).and_then(|e| world.get::<Door>(e));
    Ok(door.ok_or_else(|| format!("porte inconnue : {name}"))?.locked)
}

fn hp(s: &Shared) -> RhaiResult<i64> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    let health = world.get::<Health>(player).ok_or("le joueur n'a pas de Health")?;
    Ok(health.hp.into())
}

fn room(s: &Shared) -> RhaiResult<String> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    Ok(world.get::<InRoom>(player).ok_or("le joueur n'a pas de InRoom")?.0.clone())
}
