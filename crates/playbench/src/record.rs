//! Replay : une session jouée (actions tenues à chaque tick) devient un script
//! Rhai qui la rejoue à l'identique. Un replay sert à reproduire, pas à vérifier :
//! l'état final est proposé en assertions commentées, à décommenter pour ce qui
//! est réellement attendu.

use crate::observe::num;
use bevy::prelude::*;

/// Session enregistrée : point d'apparition (vide si aucun) et, à chaque tick, les
/// actions tenues (`VirtualInput`) et les touches pressées (`ButtonInput<KeyCode>`).
#[derive(Resource, Default, Debug)]
pub struct Recording {
    pub spawn: String,
    pub ticks: Vec<Vec<String>>,
    pub keys: Vec<Vec<String>>,
}

impl Recording {
    /// Entrées à rejouer : les actions si le jeu en a recopié, sinon les touches
    /// (jeu qui lit le clavier directement, sans couche d'actions).
    fn inputs(&self) -> &[Vec<String>] {
        if self.ticks.iter().any(|t| !t.is_empty()) || self.keys.is_empty() { &self.ticks } else { &self.keys }
    }
}

/// État final du joueur, proposé en assertions commentées.
pub struct FinalState {
    pub pos: Vec2,
    /// Composants observés du joueur : `(nom, littéral Rhai)`.
    pub observed: Vec<(String, String)>,
}

/// Génère le script Rhai qui rejoue `rec` et propose `end` en commentaires.
pub fn to_script(rec: &Recording, end: &FinalState) -> String {
    let mut out = format!("// Session enregistrée par Playbench ({} frames).\n", rec.ticks.len());
    if !rec.spawn.is_empty() {
        out += &format!("spawn_player({:?});\n", rec.spawn);
    }
    for (held, n) in runs(rec.inputs()) {
        out += &input_line(&held, n);
    }
    out += "// État final : décommenter ce qui est réellement attendu.\n";
    out += &pos_assert("x", end.pos.x);
    out += &pos_assert("y", end.pos.y);
    for (name, value) in &end.observed {
        out += &format!("// assert(player().get({name:?}) == {value}, \"{name} final\");\n");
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
        "// assert(player().pos().{axis} > {lo:.2} && player().pos().{axis} < {hi:.2}, \"{axis} final = {}\");\n",
        num(v)
    )
}
