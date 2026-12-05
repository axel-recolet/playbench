//! API temporelle : attendre une condition (voir docs/api.md).

use crate::api::{RhaiResult, set_held, step};
use crate::script::Shared;
use rhai::{Array, Engine, FnPtr, NativeCallContext};

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("wait_until", move |ctx: NativeCallContext, cond: FnPtr, max: i64| {
        wait_until(&s, &ctx, &cond, max)
    });
    let s = session.clone();
    engine.register_fn("hold_until", move |ctx: NativeCallContext, actions: Array, cond: FnPtr, max: i64| {
        let actions: Vec<String> = actions.into_iter().map(|a| a.to_string()).collect();
        hold_until(&s, &ctx, &actions, &cond, max)
    });
}

/// Maintient `actions` pendant `wait_until`, puis les relâche (même en cas d'erreur).
fn hold_until(s: &Shared, ctx: &NativeCallContext, actions: &[String], cond: &FnPtr, max: i64) -> RhaiResult<i64> {
    set_held(s, |held| held.extend(actions.iter().cloned()));
    let result = wait_for(s, ctx, cond, max);
    set_held(s, |held| held.retain(|a| !actions.contains(a)));
    result?.ok_or_else(|| format!("hold_until : condition fausse après {max} frames").into())
}

/// Avance frame par frame jusqu'à ce que `cond` soit vraie ; renvoie le nombre
/// de frames attendues. Erreur si la condition reste fausse après `max` frames.
fn wait_until(s: &Shared, ctx: &NativeCallContext, cond: &FnPtr, max: i64) -> RhaiResult<i64> {
    wait_for(s, ctx, cond, max)?.ok_or_else(|| format!("wait_until : condition fausse après {max} frames").into())
}

/// Avance jusqu'à ce que `cond` soit vraie : `Some(frames)`, ou `None` après `max` frames.
fn wait_for(s: &Shared, ctx: &NativeCallContext, cond: &FnPtr, max: i64) -> RhaiResult<Option<i64>> {
    for n in 0..=max {
        if cond.call_within_context::<bool>(ctx, ())? {
            return Ok(Some(n));
        }
        if n < max {
            step(s, 1);
        }
    }
    Ok(None)
}
