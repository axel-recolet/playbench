//! Fonctions exposées aux scénarios Rhai (voir docs/api.md).

use crate::input::VirtualInput;
use crate::observe::{get_observed, snapshot};
use crate::script::Shared;
use crate::world::{GameEvent, Player, PlayerSpawner, SpawnPoint, find_named};
use bevy::prelude::*;
use rhai::{Array, Dynamic, Engine, EvalAltResult, Map};

pub(crate) type RhaiResult<T> = Result<T, Box<EvalAltResult>>;

/// Poignée Rhai vers le joueur.
#[derive(Clone)]
pub(crate) struct PlayerHandle(pub(crate) Shared);

pub(crate) fn engine(session: &Shared) -> Engine {
    let mut engine = Engine::new();
    let s = session.clone();
    engine.on_print(move |text| print_event(&s, text));
    let s = session.clone();
    engine.on_debug(move |text, _, _| print_event(&s, text));
    let s = session.clone();
    engine.register_fn("step", move |n: i64| step(&s, n));
    let s = session.clone();
    engine.register_fn("press", move |action: &str, n: i64| press(&s, action, n));
    let s = session.clone();
    engine.register_fn("hold", move |actions: Array, n: i64| {
        let actions: Vec<String> = actions.into_iter().map(|a| a.to_string()).collect();
        hold(&s, &actions, n);
    });
    let s = session.clone();
    engine.register_fn("spawn_player", move |at: &str| spawn_player(&s, at));
    let s = session.clone();
    engine.register_fn("assert", move |ok: bool, msg: &str| {
        let mut s = s.borrow_mut();
        s.report.record(msg, ok);
        if !ok {
            crate::api_screenshot::on_failed_assert(&mut s);
            crate::api_ascii::on_failure(&mut s);
        }
    });
    let s = session.clone();
    engine.register_fn("snapshot", move || take_snapshot(&s));
    let s = session.clone();
    engine.register_type_with_name::<PlayerHandle>("Player");
    engine.register_fn("player", move || PlayerHandle(s.clone()));
    engine.register_fn("pos", |p: &mut PlayerHandle| pos(&p.0));
    engine.register_fn("get", |p: &mut PlayerHandle, comp: &str| player_get(&p.0, comp));
    crate::api_room::register(&mut engine, session);
    crate::api_entity::register(&mut engine, session);
    crate::api_ascii::register(&mut engine, session);
    crate::api_time::register(&mut engine, session);
    crate::api_events::register(&mut engine, session);
    crate::api_screenshot::register(&mut engine, session);
    crate::api_invariant::register(&mut engine, session);
    crate::api_explore::register(&mut engine, session);
    engine
}

pub(crate) fn step(s: &Shared, n: i64) {
    for _ in 0..n.max(0) {
        frame(&mut s.borrow_mut());
        crate::api_invariant::check(s);
    }
}

/// Une frame : mise à jour du jeu et journal de ses événements.
fn frame(s: &mut crate::script::Session) {
    s.app.update();
    s.report.frames += 1;
    let mut messages = s.app.world_mut().resource_mut::<Messages<GameEvent>>();
    for e in messages.drain() {
        s.report.event(&e.kind, &e.detail);
    }
}

pub(crate) fn press(s: &Shared, action: &str, n: i64) {
    hold(s, &[action.to_owned()], n);
}

/// Maintient plusieurs actions pendant `n` frames, puis les relâche.
pub(crate) fn hold(s: &Shared, actions: &[String], n: i64) {
    set_held(s, |held| held.extend(actions.iter().cloned()));
    step(s, n);
    set_held(s, |held| held.retain(|a| !actions.contains(a)));
}

pub(crate) fn set_held(s: &Shared, f: impl FnOnce(&mut Vec<String>)) {
    let mut s = s.borrow_mut();
    f(&mut s.app.world_mut().resource_mut::<VirtualInput>().held);
}

fn spawn_player(s: &Shared, at: &str) -> RhaiResult<()> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let point = find_named(world, at)
        .and_then(|e| world.get::<Transform>(e).filter(|_| world.get::<SpawnPoint>(e).is_some()))
        .map(|t| t.translation.truncate())
        .ok_or_else(|| format!("point d'apparition inconnu : {at}"))?;
    let spawner = world.get_resource::<PlayerSpawner>().ok_or("le jeu n'a pas de PlayerSpawner")?.0;
    // Un seul joueur : un nouvel appel remplace l'ancien (et ses enfants).
    let old: Vec<Entity> = world.query_filtered::<Entity, With<Player>>().iter(world).collect();
    for e in old {
        world.despawn(e);
    }
    spawner(world, point);
    Ok(())
}

pub(crate) fn player_entity(world: &mut World) -> RhaiResult<Entity> {
    let mut q = world.query_filtered::<Entity, With<Player>>();
    Ok(q.iter(world).next().ok_or("aucun joueur : appeler spawn_player d'abord")?)
}

fn pos(s: &Shared) -> RhaiResult<Map> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    let p = world.get::<Transform>(player).map(|t| t.translation).unwrap_or_default();
    let mut map = Map::new();
    map.insert("x".into(), Dynamic::from_float(p.x.into()));
    map.insert("y".into(), Dynamic::from_float(p.y.into()));
    Ok(map)
}

fn player_get(s: &Shared, comp: &str) -> RhaiResult<Dynamic> {
    let mut s = s.borrow_mut();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    Ok(get_observed(world, player, comp)?)
}

/// Longueur maximale d'un `print` dans le rapport (le rapport reste court).
const PRINT_MAX: usize = 300;

/// `print`/`debug` Rhai : événement `print` du rapport, tronqué.
fn print_event(s: &Shared, text: &str) {
    let mut detail: String = text.chars().take(PRINT_MAX).collect();
    if text.chars().count() > PRINT_MAX {
        detail.push('…');
    }
    s.borrow_mut().report.event("print", &detail);
}

/// Résumé de l'état sémantique, renvoyé au script et ajouté au rapport.
fn take_snapshot(s: &Shared) -> String {
    let mut s = s.borrow_mut();
    let text = snapshot(s.app.world_mut());
    s.report.event("snapshot", &text);
    text
}
