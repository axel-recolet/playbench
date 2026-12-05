//! `entity(name)` : position, case et composants observés d'une entité nommée ; `ui_text(name)` : texte
//! d'un nœud d'UI nommé (voir docs/api.md).

use crate::api::RhaiResult;
use crate::observe::{get_observed, named_with};
use crate::script::Shared;
use crate::world::{Cell, find_named};
use bevy::prelude::*;
use rhai::{Array, Dynamic, Engine, Map};

/// Poignée Rhai vers une entité nommée, résolue à chaque appel.
#[derive(Clone)]
struct EntityHandle(Shared, String);

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_type_with_name::<EntityHandle>("Entity");
    engine.register_fn("entity", move |name: &str| EntityHandle(s.clone(), name.into()));
    engine.register_fn("pos", |e: &mut EntityHandle| pos(e));
    engine.register_fn("cell", |e: &mut EntityHandle| cell(e));
    engine.register_fn("get", |e: &mut EntityHandle, comp: &str| get(e, comp));
    engine.register_fn("name", |e: &mut EntityHandle| e.1.clone());
    let s = session.clone();
    engine.register_fn("entities_with", move |comp: &str| entities_with(&s, comp));
    let s = session.clone();
    engine.register_fn("ui_text", move |name: &str| ui_text(&s, name));
}

fn with_entity<T>(e: &EntityHandle, f: impl FnOnce(&World, Entity) -> Option<T>) -> RhaiResult<T> {
    let mut s = e.0.borrow_mut();
    let world = s.app.world_mut();
    let id = find_named(world, &e.1).ok_or_else(|| format!("entité inconnue : {}", e.1))?;
    Ok(f(world, id).ok_or_else(|| format!("{} : composant absent", e.1))?)
}

fn xy(x: Dynamic, y: Dynamic) -> Map {
    Map::from([("x".into(), x), ("y".into(), y)])
}

fn pos(e: &EntityHandle) -> RhaiResult<Map> {
    let p = with_entity(e, |w, id| w.get::<Transform>(id).map(|t| t.translation))?;
    Ok(xy(Dynamic::from_float(p.x.into()), Dynamic::from_float(p.y.into())))
}

fn cell(e: &EntityHandle) -> RhaiResult<Map> {
    let c = with_entity(e, |w, id| w.get::<Cell>(id).copied())?;
    Ok(xy(Dynamic::from_int(c.x.into()), Dynamic::from_int(c.y.into())))
}

fn get(e: &EntityHandle, comp: &str) -> RhaiResult<Dynamic> {
    let mut s = e.0.borrow_mut();
    let world = s.app.world_mut();
    let id = find_named(world, &e.1).ok_or_else(|| format!("entité inconnue : {}", e.1))?;
    Ok(get_observed(world, id, comp)?)
}

/// Poignées des entités nommées portant le composant observé `comp`, triées par nom.
fn entities_with(s: &Shared, comp: &str) -> RhaiResult<Array> {
    let names = named_with(s.borrow_mut().app.world_mut(), comp)?;
    Ok(names.into_iter().map(|n| Dynamic::from(EntityHandle(s.clone(), n))).collect())
}

fn ui_text(s: &Shared, name: &str) -> RhaiResult<String> {
    let e = EntityHandle(s.clone(), name.into());
    with_entity(&e, |w, id| w.get::<Text>(id).map(|t| t.0.clone()))
}
