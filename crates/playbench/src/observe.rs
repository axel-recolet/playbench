//! État sémantique : les composants `#[derive(Observable)]` se résument en
//! texte court, et `snapshot` liste les entités nommées qui en portent.
//! `get(nom)` (Rhai) lit un composant observé en valeur typée (`Dynamic`).

use bevy::prelude::*;
use rhai::{Array, Dynamic, Map};

pub use playbench_derive::Observable;

/// Composant qui sait se résumer en texte lisible par un agent.
pub trait Observable {
    /// Nom du composant, utilisé par `get(nom)`.
    const NAME: &'static str;
    fn observe(&self, world: &World) -> String;
    /// Valeur Rhai : `true` (unit struct), la valeur (tuple à un champ),
    /// un tableau (tuple) ou une map (champs nommés).
    fn dynamic(&self, world: &World) -> Dynamic;
}

/// Valeur d'un champ observé.
pub trait ObserveValue {
    fn value(&self, world: &World) -> String;
    fn dynamic(&self, world: &World) -> Dynamic;
}

/// Nombre court : 2 décimales au plus, sans zéros inutiles.
pub fn num(x: f32) -> String {
    let s = format!("{x:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

impl ObserveValue for f32 {
    fn value(&self, _: &World) -> String {
        num(*self)
    }
    fn dynamic(&self, _: &World) -> Dynamic {
        Dynamic::from_float((*self).into())
    }
}

impl ObserveValue for Vec2 {
    fn value(&self, _: &World) -> String {
        format!("({},{})", num(self.x), num(self.y))
    }
    fn dynamic(&self, w: &World) -> Dynamic {
        Map::from([("x".into(), self.x.dynamic(w)), ("y".into(), self.y.dynamic(w))]).into()
    }
}

/// Une entité s'affiche par son `Name`, sinon par son identifiant.
impl ObserveValue for Entity {
    fn value(&self, world: &World) -> String {
        match world.get::<Name>(*self) {
            Some(n) => n.as_str().into(),
            None => format!("{self}"),
        }
    }
    fn dynamic(&self, world: &World) -> Dynamic {
        self.value(world).into()
    }
}

impl<T: ObserveValue> ObserveValue for Option<T> {
    fn value(&self, world: &World) -> String {
        self.as_ref().map_or("none".into(), |v| v.value(world))
    }
    fn dynamic(&self, world: &World) -> Dynamic {
        self.as_ref().map_or(Dynamic::UNIT, |v| v.dynamic(world))
    }
}

/// Une liste s'affiche `[a,b]`.
impl<T: ObserveValue> ObserveValue for Vec<T> {
    fn value(&self, world: &World) -> String {
        let items: Vec<String> = self.iter().map(|v| v.value(world)).collect();
        format!("[{}]", items.join(","))
    }
    fn dynamic(&self, world: &World) -> Dynamic {
        self.iter().map(|v| v.dynamic(world)).collect::<Array>().into()
    }
}

macro_rules! int_value {
    ($($t:ty),*) => {$(
        impl ObserveValue for $t {
            fn value(&self, _: &World) -> String { self.to_string() }
            fn dynamic(&self, _: &World) -> Dynamic { Dynamic::from_int(*self as i64) }
        }
    )*};
}
int_value!(i32, i64, u8, u32, u64, usize);

impl ObserveValue for bool {
    fn value(&self, _: &World) -> String {
        self.to_string()
    }
    fn dynamic(&self, _: &World) -> Dynamic {
        (*self).into()
    }
}

impl ObserveValue for String {
    fn value(&self, _: &World) -> String {
        self.clone()
    }
    fn dynamic(&self, _: &World) -> Dynamic {
        self.clone().into()
    }
}

/// Composant observable enregistré : son nom, son résumé texte et sa valeur Rhai.
#[derive(Clone, Copy)]
struct Observer {
    name: &'static str,
    text: fn(&World, Entity) -> Option<String>,
    dynamic: fn(&World, Entity) -> Option<Dynamic>,
}

/// Composants observables enregistrés, dans l'ordre d'enregistrement.
#[derive(Resource, Default)]
pub struct Observers(Vec<Observer>);

/// `app.observe::<T>()` : rend le composant `T` visible dans `snapshot`.
pub trait ObserveAppExt {
    fn observe<T: Component + Observable>(&mut self) -> &mut Self;
    /// Rend la ressource `T` lisible par `resource(nom)` (Rhai).
    fn observe_resource<T: Resource + Observable>(&mut self) -> &mut Self;
}

impl ObserveAppExt for App {
    fn observe<T: Component + Observable>(&mut self) -> &mut Self {
        let o = Observer {
            name: T::NAME,
            text: |w, e| w.get::<T>(e).map(|c| c.observe(w)),
            dynamic: |w, e| w.get::<T>(e).map(|c| c.dynamic(w)),
        };
        self.world_mut().get_resource_or_init::<Observers>().0.push(o);
        self
    }

    fn observe_resource<T: Resource + Observable>(&mut self) -> &mut Self {
        let o = ResourceObserver { name: T::NAME, dynamic: |w| w.get_resource::<T>().map(|r| r.dynamic(w)) };
        self.world_mut().get_resource_or_init::<ResourceObservers>().0.push(o);
        self
    }
}

/// Ressource observable enregistrée : son nom et sa valeur Rhai.
#[derive(Clone, Copy)]
struct ResourceObserver {
    name: &'static str,
    dynamic: fn(&World) -> Option<Dynamic>,
}

/// Ressources observables enregistrées.
#[derive(Resource, Default)]
pub struct ResourceObservers(Vec<ResourceObserver>);

/// Valeur de la ressource observée `name` (`()` si elle est absente du monde).
/// Erreur si aucune ressource observée ne porte ce nom.
pub fn get_resource(world: &World, name: &str) -> Result<Dynamic, String> {
    let all = world.get_resource::<ResourceObservers>().map(|o| o.0.clone()).unwrap_or_default();
    let o = all.into_iter().find(|o| o.name == name);
    let o = o.ok_or_else(|| format!("ressource non observée : {name}"))?;
    Ok((o.dynamic)(world).unwrap_or(Dynamic::UNIT))
}

fn observers(world: &World) -> Vec<Observer> {
    world.get_resource::<Observers>().map(|o| o.0.clone()).unwrap_or_default()
}

/// Valeur du composant observé `name` sur `e` (`()` s'il est absent).
/// Erreur si aucun composant observé ne porte ce nom.
pub fn get_observed(world: &World, e: Entity, name: &str) -> Result<Dynamic, String> {
    let o = observers(world).into_iter().find(|o| o.name == name);
    let o = o.ok_or_else(|| format!("composant non observé : {name}"))?;
    Ok((o.dynamic)(world, e).unwrap_or(Dynamic::UNIT))
}

/// Entités portant le composant observé `name` : `(nom, entité)`, les nommées
/// d'abord (triées par nom), puis les autres (par identifiant).
pub fn with_component(world: &mut World, name: &str) -> Result<Vec<(Option<String>, Entity)>, String> {
    let o = observers(world).into_iter().find(|o| o.name == name);
    let o = o.ok_or_else(|| format!("composant non observé : {name}"))?;
    let mut q = world.query::<(Entity, Option<&Name>)>();
    let world = &*world;
    let mut found: Vec<(Option<String>, Entity)> = q
        .iter(world)
        .filter(|(e, _)| (o.dynamic)(world, *e).is_some())
        .map(|(e, n)| (n.map(|n| n.as_str().to_owned()), e))
        .collect();
    found.sort_by(|a, b| (a.0.is_none(), &a.0, a.1).cmp(&(b.0.is_none(), &b.0, b.1)));
    Ok(found)
}

/// Tous les composants observés présents sur `e` : `(nom, valeur)`.
pub fn all_observed(world: &World, e: Entity) -> Vec<(&'static str, Dynamic)> {
    observers(world).iter().filter_map(|o| Some((o.name, (o.dynamic)(world, e)?))).collect()
}

/// Une ligne par entité nommée placée (`Transform`) ou portant un composant
/// observable, triées par nom : `nom pos=(x,y) Comp Comp{..}`. Les entités
/// nommées sans composant observé (clés, piques…) apparaissent avec leur position ;
/// celles sans nom s'appellent `player` (le joueur) ou `#index`.
pub fn snapshot(world: &mut World) -> String {
    let observers = observers(world);
    let mut q = world.query::<(Entity, Option<&Name>, Option<&Transform>, Has<crate::world::Player>)>();
    let world = &*world;
    let mut lines: Vec<String> = q
        .iter(world)
        .filter_map(|(e, name, t, player)| {
            let comps: Vec<String> = observers.iter().filter_map(|o| (o.text)(world, e)).collect();
            let label = match name {
                Some(n) => n.as_str().to_owned(),
                None if player => "player".into(),
                None if !comps.is_empty() => format!("#{}", e.index()),
                None => return None,
            };
            (!comps.is_empty() || t.is_some()).then(|| line(&label, t, &comps, world))
        })
        .collect();
    lines.sort();
    lines.join("\n")
}

fn line(name: &str, t: Option<&Transform>, comps: &[String], world: &World) -> String {
    let pos = t.map(|t| format!(" pos={}", t.translation.truncate().value(world)));
    let line = format!("{name}{} {}", pos.unwrap_or_default(), comps.join(" "));
    line.trim_end().into()
}
