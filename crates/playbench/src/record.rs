//! Replay : une session jouée (actions tenues à chaque tick) devient un script
//! Rhai qui la rejoue à l'identique, suivi d'assertions sur l'état final.

use crate::observe::num;
use bevy::prelude::*;

/// Session enregistrée : point d'apparition et actions tenues à chaque tick.
#[derive(Resource, Default, Debug)]
pub struct Recording {
    pub spawn: String,
    pub ticks: Vec<Vec<String>>,
}

/// État final du joueur, transformé en assertions de non-régression.
pub struct FinalState {
    pub pos: Vec2,
    pub hp: Option<i32>,
    /// Composants observés du joueur à valeur simple : `(nom, littéral Rhai)`.
    pub observed: Vec<(String, String)>,
}

/// Génère le script Rhai qui rejoue `rec` et vérifie `end`.
pub fn to_script(rec: &Recording, end: &FinalState) -> String {
    let mut out = format!("// Session enregistrée par Playbench ({} frames).\n", rec.ticks.len());
    out += &format!("spawn_player({:?});\n", rec.spawn);
    for (held, n) in runs(&rec.ticks) {
        out += &input_line(&held, n);
    }
    out += &pos_assert("x", end.pos.x);
    out += &pos_assert("y", end.pos.y);
    if let Some(hp) = end.hp {
        out += &format!("assert(player().hp() == {hp}, \"PV finaux = {hp}\");\n");
    }
    for (name, value) in &end.observed {
        out += &format!("assert(player().get({name:?}) == {value}, \"{name} final\");\n");
    }
    out
}

/// Regroupe les ticks consécutifs qui tiennent les mêmes actions (triées).
fn runs(ticks: &[Vec<String>]) -> Vec<(Vec<String>, usize)> {
    let mut runs: Vec<(Vec<String>, usize)> = Vec::new();
    for tick in ticks {
        let mut held = tick.clone();
        held.sort();
        held.dedup();
        match runs.last_mut() {
            Some((last, n)) if *last == held => *n += 1,
            _ => runs.push((held, 1)),
        }
    }
    runs
}

fn input_line(held: &[String], n: usize) -> String {
    match held {
        [] => format!("step({n});\n"),
        [one] => format!("press({one:?}, {n});\n"),
        many => format!("hold({many:?}, {n});\n"),
    }
}

/// Assertion de position à 0,01 près.
fn pos_assert(axis: &str, v: f32) -> String {
    let (lo, hi) = (v - 0.01, v + 0.01);
    format!(
        "assert(player().pos().{axis} > {lo:.2} && player().pos().{axis} < {hi:.2}, \"{axis} final = {}\");\n",
        num(v)
    )
}
