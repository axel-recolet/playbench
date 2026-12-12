//! `explore(opts)` : entrées aléatoires déterministes sous invariants
//! (voir docs/api.md). S'arrête au premier problème et rapporte le replay.

use crate::api::{RhaiResult, player_entity, set_held, step};
use crate::explore::{DeathLoop, Progress, Rng, Segment, pick, replay_script};
use crate::script::Shared;
use bevy::prelude::*;
use rhai::{Dynamic, Engine, FnPtr, Map};

/// Paramètres lus dans la map Rhai.
struct Opts {
    seed: u64,
    frames: u64,
    weights: Vec<(String, u64)>,
    stall: u64,
    segment: u64,
    deaths: u64,
    /// But optionnel (ex. fin du niveau) : l'atteindre arrête l'exploration sans problème.
    goal: Option<FnPtr>,
}

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("explore", move |opts: Map| explore(&s, &opts));
}

fn int(opts: &Map, key: &str, default: i64) -> RhaiResult<u64> {
    let v = opts.get(key).map_or(Ok(default), |v| v.as_int().map_err(|_| format!("explore : {key} doit être un entier")))?;
    Ok(v.max(0) as u64)
}

fn parse(opts: &Map) -> RhaiResult<Opts> {
    let actions = opts.get("actions").and_then(|a| a.read_lock::<Map>().map(|m| m.clone()));
    let actions = actions.ok_or("explore : actions attendu, ex. #{ right: 3, jump: 2, left: 1 }")?;
    let weights = actions.iter().map(|(k, v)| Ok((k.to_string(), v.as_int().map_err(|_| "explore : poids entier attendu")?.max(0) as u64)));
    let weights = weights.collect::<RhaiResult<Vec<_>>>()?;
    if weights.iter().all(|(_, w)| *w == 0) {
        return Err("explore : au moins une action de poids > 0".into());
    }
    let (seed, frames) = (int(opts, "seed", 0)?, int(opts, "frames", 3600)?);
    let goal = opts.get("goal").map(|g| g.clone().try_cast::<FnPtr>().ok_or("explore : goal doit être une closure, ex. || cond")).transpose()?;
    let (stall, segment, deaths) = (int(opts, "stall", 1200)?, int(opts, "segment", 120)?, int(opts, "deaths", 3)?);
    Ok(Opts { seed, frames, weights, stall, segment, deaths, goal })
}

/// État observé après une frame : position, échecs et morts cumulés.
fn observe(s: &Shared) -> RhaiResult<(Vec2, usize, u64)> {
    let mut s = s.borrow_mut();
    let failed = s.report.assertions.iter().filter(|a| !a.ok).count();
    let deaths = s.report.events.iter().filter(|e| e.kind == "death").map(|e| e.count as u64).sum();
    let world = s.app.world_mut();
    let player = player_entity(world)?;
    Ok((world.get::<Transform>(player).map_or(Vec2::ZERO, |t| t.translation.truncate()), failed, deaths))
}

fn explore(s: &Shared, opts: &Map) -> RhaiResult<Map> {
    let o = parse(opts)?;
    let (pos, failed0, deaths0) = observe(s)?;
    let mut watch = Watch { progress: Progress::new(pos, 0, o.stall), deaths: DeathLoop::new(o.deaths), seen: deaths0 };
    let (mut rng, mut done, mut segments) = (Rng::new(o.seed), 0, Vec::<Segment>::new());
    let (mut problem, mut reached) = (None, false);
    while done < o.frames && problem.is_none() && !reached {
        let seg = pick(&mut rng, &o.weights, o.segment);
        let mut played = Segment { actions: seg.actions.clone(), frames: 0 };
        set_held(s, |h| h.extend(seg.actions.iter().cloned()));
        while played.frames < seg.frames.min(o.frames - done) && problem.is_none() && !reached {
            step(s, 1);
            (played.frames, done) = (played.frames + 1, done + 1);
            let (pos, failed, deaths) = observe(s)?;
            problem = watch.detect(&o, pos, done, failed > failed0, deaths);
            reached = problem.is_none() && goal_reached(s, &o)?;
        }
        set_held(s, |h| h.retain(|a| !seg.actions.contains(a)));
        segments.push(played);
    }
    let mut res = finish(s, &o, problem, done, &segments);
    res.insert("reached".into(), Dynamic::from_bool(reached));
    Ok(res)
}

/// Vrai si le but est atteint (appel sans emprunt de la session en cours).
fn goal_reached(s: &Shared, o: &Opts) -> RhaiResult<bool> {
    let Some(goal) = &o.goal else { return Ok(false) };
    let Some((engine, ast)) = s.borrow().runtime.clone() else { return Ok(false) };
    goal.call::<bool>(&engine, &ast, ()).map_err(|e| format!("explore : goal : {e}").into())
}

/// Détecteurs de l'exploration.
struct Watch {
    progress: Progress,
    deaths: DeathLoop,
    /// Morts déjà comptées (cumul du journal).
    seen: u64,
}

impl Watch {
    /// Premier problème de la frame, s'il y en a un.
    fn detect(&mut self, o: &Opts, pos: Vec2, frame: u64, violated: bool, deaths: u64) -> Option<String> {
        let died = deaths > self.seen;
        self.seen = deaths;
        if died {
            self.progress.died(frame);
        }
        if violated {
            Some("invariant".into())
        } else if died && self.deaths.death(frame) {
            Some(format!("exploration (graine {}) : {} morts en boucle", o.seed, o.deaths))
        } else if self.progress.update(pos, frame) {
            let at = format!("x = {:.0}, y = {:.0}", pos.x, pos.y);
            Some(format!("exploration (graine {}) : joueur bloqué, aucune nouvelle zone depuis {} frames ({at})", o.seed, o.stall))
        } else {
            None
        }
    }
}

/// Rapporte le problème (assertion, vue, replay) et construit le résultat.
fn finish(s: &Shared, o: &Opts, problem: Option<String>, done: u64, segments: &[Segment]) -> Map {
    let replay = replay_script(segments);
    let mut s = s.borrow_mut();
    if let Some(p) = problem.as_deref() {
        if p != "invariant" {
            s.report.record(p, false);
            crate::api_screenshot::on_failed_assert(&mut s);
            crate::api_ascii::on_failure(&mut s);
        }
        s.report.event("replay", &format!("// explore graine {}, à placer après le setup\n{replay}", o.seed));
    }
    let mut map = Map::new();
    map.insert("frames".into(), Dynamic::from_int(done as i64));
    map.insert("found".into(), Dynamic::from_bool(problem.is_some()));
    map.insert("replay".into(), replay.into());
    map
}
