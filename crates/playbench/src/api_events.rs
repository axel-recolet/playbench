//! Lecture du journal d'événements du jeu (voir docs/api.md).

use crate::script::Shared;
use rhai::{Array, Dynamic, Engine};

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("events", move |kind: &str| -> Array {
        details(&s, kind).into_iter().map(Dynamic::from).collect()
    });
    let s = session.clone();
    engine.register_fn("last_event", move |kind: &str| -> Dynamic {
        details(&s, kind).pop().map_or(Dynamic::UNIT, Dynamic::from)
    });
}

/// Détails des événements de ce type, dans l'ordre.
fn details(s: &Shared, kind: &str) -> Vec<String> {
    let s = s.borrow();
    s.report.events.iter().filter(|e| e.kind == kind).map(|e| e.detail.clone()).collect()
}
