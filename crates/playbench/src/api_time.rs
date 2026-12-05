//! API temporelle : attendre une condition (voir docs/api.md).

use crate::api::{RhaiResult, step};
use crate::script::Shared;
use rhai::{Engine, FnPtr, NativeCallContext};

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("wait_until", move |ctx: NativeCallContext, cond: FnPtr, max: i64| {
        wait_until(&s, &ctx, &cond, max)
    });
}

/// Avance frame par frame jusqu'à ce que `cond` soit vraie ; renvoie le nombre
/// de frames attendues. Erreur si la condition reste fausse après `max` frames.
fn wait_until(s: &Shared, ctx: &NativeCallContext, cond: &FnPtr, max: i64) -> RhaiResult<i64> {
    for n in 0..=max {
        if cond.call_within_context::<bool>(ctx, ())? {
            return Ok(n);
        }
        if n < max {
            step(s, 1);
        }
    }
    Err(format!("wait_until : condition fausse après {max} frames").into())
}
