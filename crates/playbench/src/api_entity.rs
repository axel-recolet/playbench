//! `entity(name)` : position, case et composants observés d'une entité nommée ; `ui_text(name)` : texte
//! d'un nœud d'UI nommé ; `resource(name)` : ressource observée (voir docs/api.md).

use crate::api::RhaiResult;
use crate::observe::{get_observed, with_component};
use crate::script::Shared;
use crate::world::{Cell, find_named};
use bevy::prelude::*;
use rhai::{Array, Dynamic, Engine, Map};

/// Poignée Rhai vers une entité : par nom (résolu à chaque appel) ou, pour une
/// entité sans `Name`, par identifiant.
#[derive(Clone)]
struct EntityHandle(Shared, Target);

#[derive(Clone)]
enum Target {
    Named(String),
    Id(Entity),
}

impl Target {
    fn label(&self) -> String {
        match self {
            Target::Named(n) => n.clone(),
            Target::Id(e) => e.to_string(),
        }
    }

    fn resolve(&self, world: &mut World) -> RhaiResult<Entity> {
        let id = match self {
            Target::Named(n) => find_named(world, n),
            Target::Id(e) => world.get_entity(*e).ok().map(|e| e.id()),
        };
        Ok(id.ok_or_else(|| format!("entité inconnue : {}", self.label()))?)
    }
}

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_type_with_name::<EntityHandle>("Entity");
    engine.register_fn("entity", move |name: &str| EntityHandle(s.clone(), Target::Named(name.into())));
    engine.register_fn("pos", |e: &mut EntityHandle| pos(e));
    engine.register_fn("cell", |e: &mut EntityHandle| cell(e));
    engine.register_fn("get", |e: &mut EntityHandle, comp: &str| get(e, comp));
    engine.register_fn("name", |e: &mut EntityHandle| e.1.label());
    let s = session.clone();
    engine.register_fn("entities_with", move |comp: &str| entities_with(&s, comp));
    let s = session.clone();
    engine.register_fn("ui_text", move |name: &str| ui_text(&s, name));
    let s = session.clone();
    engine.register_fn("resource", move |name: &str| -> RhaiResult<Dynamic> {
        Ok(crate::observe::get_resource(s.borrow().app.world(), name)?)
    });
}

fn with_entity<T>(e: &EntityHandle, f: impl FnOnce(&World, Entity) -> Option<T>) -> RhaiResult<T> {
    let mut s = e.0.borrow_mut();
    let world = s.app.world_mut();
    let id = e.1.resolve(world)?;
    Ok(f(world, id).ok_or_else(|| format!("{} : composant absent", e.1.label()))?)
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
    let id = e.1.resolve(world)?;
    Ok(get_observed(world, id, comp)?)
}

/// Poignées des entités portant le composant observé `comp` : nommées (triées par
/// nom), puis sans nom (par identifiant).
fn entities_with(s: &Shared, comp: &str) -> RhaiResult<Array> {
    let found = with_component(s.borrow_mut().app.world_mut(), comp)?;
    let target = |(name, id): (Option<String>, Entity)| name.map_or(Target::Id(id), Target::Named);
    Ok(found.into_iter().map(|f| Dynamic::from(EntityHandle(s.clone(), target(f)))).collect())
}

fn ui_text(s: &Shared, name: &str) -> RhaiResult<String> {
    let e = EntityHandle(s.clone(), Target::Named(name.into()));
    with_entity(&e, |w, id| w.get::<Text>(id).map(|t| t.0.clone()))
}
