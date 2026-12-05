//! Invariants : règles déclarées une fois et vérifiées après chaque frame
//! (voir docs/api.md). Seule la première violation de chaque invariant est
//! rapportée, avec sa frame et la vue ASCII d'échec.

use crate::script::Shared;
use rhai::{AST, Engine, FnPtr};
use std::rc::Rc;

/// Règle déclarée par le script ; désactivée après sa première violation.
#[derive(Clone)]
pub(crate) struct Invariant {
    name: String,
    cond: FnPtr,
    violated: bool,
}

/// Moteur et script compilé, nécessaires pour appeler les closures hors d'un appel Rhai.
pub(crate) type Runtime = (Rc<Engine>, Rc<AST>);

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("invariant", move |name: &str, cond: FnPtr| {
        let inv = Invariant { name: name.into(), cond, violated: false };
        s.borrow_mut().invariants.push(inv);
    });
}

/// Vérifie les invariants actifs (appelé après chaque frame, sans emprunt en cours).
pub(crate) fn check(s: &Shared) {
    let (runtime, invariants) = {
        let s = s.borrow();
        (s.runtime.clone(), s.invariants.clone())
    };
    let Some((engine, ast)) = runtime else { return };
    for (i, inv) in invariants.iter().enumerate().filter(|(_, inv)| !inv.violated) {
        let detail = match inv.cond.call::<bool>(&engine, &ast, ()) {
            Ok(true) => continue,
            Ok(false) => None,
            Err(e) => Some(e.to_string()),
        };
        let mut s = s.borrow_mut();
        s.invariants[i].violated = true;
        s.report.violation(&format!("invariant : {}", inv.name), detail);
        crate::api_screenshot::on_failed_assert(&mut s);
        crate::api_ascii::on_failure(&mut s);
    }
}
