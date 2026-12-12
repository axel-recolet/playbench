//! `ascii(cols, rows)` : vue ASCII de la scène autour du joueur (voir docs/api.md).

use crate::api::{RhaiResult, player_entity};
use crate::ascii::{Glyph, View, render};
use crate::footprint::footprint;
use crate::observe::all_observed;
use crate::script::{Session, Shared};
use crate::world::Player;
use bevy::prelude::*;
use rhai::Engine;

/// Taille d'une case de la vue, en pixels du monde.
const CELL: f32 = 16.0;
/// Taille de la vue ajoutée automatiquement au premier échec.
const FAIL_COLS: i64 = 40;
const FAIL_ROWS: i64 = 10;

pub(crate) fn register(engine: &mut Engine, session: &Shared) {
    let s = session.clone();
    engine.register_fn("ascii", move |cols: i64, rows: i64| ascii(&s, cols, rows));
}

fn ascii(s: &Shared, cols: i64, rows: i64) -> RhaiResult<String> {
    let mut s = s.borrow_mut();
    let text = view_text(s.app.world_mut(), cols, rows)?;
    s.report.event("ascii", &text);
    Ok(text)
}

/// Au premier échec (assertion ou erreur de script), ajoute au rapport une vue
/// ASCII de `FAIL_COLS` × `FAIL_ROWS` (événement `fail_view`), s'il y a un joueur.
pub(crate) fn on_failure(s: &mut Session) {
    if s.report.events.iter().any(|e| e.kind == "fail_view") {
        return;
    }
    if let Ok(text) = view_text(s.app.world_mut(), FAIL_COLS, FAIL_ROWS) {
        s.report.event("fail_view", &text);
    }
}

/// Vue centrée sur le joueur, suivie de la légende des lettres affichées.
fn view_text(world: &mut World, cols: i64, rows: i64) -> RhaiResult<String> {
    let player = player_entity(world)?;
    let center = world.get::<Transform>(player).map_or(Vec2::ZERO, |t| t.translation.truncate());
    let view = View { center, cols: cols.clamp(1, 200) as usize, rows: rows.clamp(1, 100) as usize, cell: CELL };
    let (glyphs, legend) = glyphs(world);
    let text = render(&glyphs, &view);
    let shown = legend_line(legend.into_iter().filter(|(ch, _)| text.contains(*ch)));
    Ok(if shown.is_empty() { text } else { format!("{text}
{shown}") })
}

/// Sprites et meshes 2D : `#` pour les grands ou anonymes (sols, murs), première
/// lettre du nom pour les petits (à défaut, du premier composant observé, quelle que
/// soit la taille), `@` pour
/// le joueur ; dessinés dans cet ordre.
fn glyphs(world: &mut World) -> (Vec<Glyph>, Vec<(char, String)>) {
    let mut q = world.query_filtered::<(Entity, &Transform, Option<&Name>, Has<Player>), Or<(With<Sprite>, With<Mesh2d>)>>();
    let world = &*world;
    let (mut big, mut small, mut player, mut legend) = (vec![], vec![], vec![], vec![]);
    for (e, t, name, is_player) in q.iter(world) {
        let Some(size) = footprint(world, e) else { continue };
        let center = t.translation.truncate();
        // Un nom ne compte que pour une petite entité ; un composant observé, toujours.
        let named = name.map(|n| n.as_str().to_owned()).filter(|_| size.max_element() <= 2.0 * CELL);
        let label = named.or_else(|| observed_label(world, e));
        let letter = label.as_deref().and_then(initial);
        match (is_player, letter) {
            (true, _) => player.push(Glyph { ch: '@', center, size }),
            (false, Some(ch)) => {
                legend.push((ch, label.unwrap_or_default()));
                small.push(Glyph { ch, center, size });
            }
            (false, None) => big.push(Glyph { ch: '#', center, size }),
        }
    }
    legend.sort();
    legend.dedup();
    (big.into_iter().chain(small).chain(player).collect(), legend)
}

/// Nom du premier composant observé d'une entité sans `Name` (ex. `"Ball"`).
fn observed_label(world: &World, e: Entity) -> Option<String> {
    all_observed(world, e).into_iter().map(|(n, _)| n).find(|n| *n != "Player").map(Into::into)
}

/// Légende `a=nom1,nom2 b=nom3` à partir de paires triées par lettre.
fn legend_line(pairs: impl Iterator<Item = (char, String)>) -> String {
    let mut groups: Vec<(char, Vec<String>)> = Vec::new();
    for (ch, name) in pairs {
        match groups.last_mut() {
            Some((last, names)) if *last == ch => names.push(name),
            _ => groups.push((ch, vec![name])),
        }
    }
    groups.iter().map(|(ch, names)| format!("{ch}={}", names.join(","))).collect::<Vec<_>>().join(" ")
}

/// Première lettre (minuscule) du dernier segment du nom : `room2/key_red` → `k`.
fn initial(name: &str) -> Option<char> {
    name.rsplit('/').next()?.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_ascii_lowercase())
}
