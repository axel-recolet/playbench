//! État sémantique : les composants `#[derive(Observable)]` se résument en
//! texte court, et `snapshot` liste les entités nommées qui en portent.

use bevy::prelude::*;

pub use playbench_derive::Observable;

/// Composant qui sait se résumer en texte lisible par un agent.
pub trait Observable {
    fn observe(&self, world: &World) -> String;
}

/// Valeur d'un champ observé.
pub trait ObserveValue {
    fn value(&self, world: &World) -> String;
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
}

impl ObserveValue for Vec2 {
    fn value(&self, _: &World) -> String {
        format!("({},{})", num(self.x), num(self.y))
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
}

impl<T: ObserveValue> ObserveValue for Option<T> {
    fn value(&self, world: &World) -> String {
        self.as_ref().map_or("none".into(), |v| v.value(world))
    }
}

/// Une liste s'affiche `[a,b]`.
impl<T: ObserveValue> ObserveValue for Vec<T> {
    fn value(&self, world: &World) -> String {
        let items: Vec<String> = self.iter().map(|v| v.value(world)).collect();
        format!("[{}]", items.join(","))
    }
}

macro_rules! display_value {
    ($($t:ty),*) => {$(
        impl ObserveValue for $t {
            fn value(&self, _: &World) -> String { self.to_string() }
        }
    )*};
}
display_value!(bool, i32, i64, u8, u32, u64, usize, String);

type ObserveFn = fn(&World, Entity) -> Option<String>;

/// Composants observables enregistrés, dans l'ordre d'enregistrement.
#[derive(Resource, Default)]
pub struct Observers(Vec<ObserveFn>);

/// `app.observe::<T>()` : rend le composant `T` visible dans `snapshot`.
pub trait ObserveAppExt {
    fn observe<T: Component + Observable>(&mut self) -> &mut Self;
}

impl ObserveAppExt for App {
    fn observe<T: Component + Observable>(&mut self) -> &mut Self {
        let f: ObserveFn = |w, e| w.get::<T>(e).map(|c| c.observe(w));
        self.world_mut().get_resource_or_init::<Observers>().0.push(f);
        self
    }
}

/// Une ligne par entité nommée portant au moins un composant observable,
/// triées par nom : `nom pos=(x,y) Comp Comp{..}`.
pub fn snapshot(world: &mut World) -> String {
    let observers = world.get_resource::<Observers>().map(|o| o.0.clone()).unwrap_or_default();
    let mut q = world.query::<(Entity, &Name, Option<&Transform>)>();
    let world = &*world;
    let mut lines: Vec<String> = q
        .iter(world)
        .filter_map(|(e, name, t)| {
            let comps: Vec<String> = observers.iter().filter_map(|f| f(world, e)).collect();
            (!comps.is_empty()).then(|| line(name, t, &comps, world))
        })
        .collect();
    lines.sort();
    lines.join("\n")
}

fn line(name: &Name, t: Option<&Transform>, comps: &[String], world: &World) -> String {
    let pos = t.map(|t| format!(" pos={}", t.translation.truncate().value(world)));
    format!("{name}{} {}", pos.unwrap_or_default(), comps.join(" "))
}
