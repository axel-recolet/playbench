//! Enregistreur : note les actions tenues (`VirtualInput`) à chaque tick fixe et,
//! à la sortie du jeu (`AppExit`), écrit le script de replay.

use crate::input::VirtualInput;
use crate::record::{FinalState, Recording, to_script};
use crate::observe::all_observed;
use crate::world::{Health, Player, SpawnPoint};
use rhai::Dynamic;
use bevy::app::OnAppExitSystems;
use bevy::prelude::*;
use std::path::PathBuf;

/// Chemin du script de replay à écrire.
#[derive(Resource)]
struct RecordPath(PathBuf);

pub(crate) fn plugin(app: &mut App, path: PathBuf) {
    app.insert_resource(RecordPath(path))
        .init_resource::<Recording>()
        .add_systems(FixedFirst, record_tick)
        // Après la sortie émise par `bevy_window` (fenêtre fermée), elle aussi dans `Last`.
        .add_systems(Last, write_on_exit.in_set(OnAppExitSystems));
}

fn record_tick(
    mut rec: ResMut<Recording>,
    input: Res<VirtualInput>,
    players: Query<&Transform, With<Player>>,
    points: Query<(&Name, &Transform), With<SpawnPoint>>,
) {
    let Some(player) = players.iter().next() else { return };
    if rec.spawn.is_empty() {
        let at = player.translation.truncate();
        let point = points.iter().find(|(_, t)| t.translation.truncate() == at);
        rec.spawn = point.map_or("spawn".into(), |(n, _)| n.as_str().into());
    }
    rec.ticks.push(input.held.clone());
}

fn write_on_exit(world: &mut World, mut done: Local<bool>) {
    if *done || world.resource::<Messages<AppExit>>().is_empty() {
        return;
    }
    *done = true;
    let Some(end) = final_state(world) else { return };
    let script = to_script(world.resource::<Recording>(), &end);
    let path = &world.resource::<RecordPath>().0;
    match std::fs::write(path, script) {
        Ok(()) => println!("playbench : replay écrit dans {}", path.display()),
        Err(e) => eprintln!("playbench : écriture du replay impossible : {e}"),
    }
}

fn final_state(world: &mut World) -> Option<FinalState> {
    let mut q = world.query_filtered::<(Entity, &Transform, Option<&Health>), With<Player>>();
    let (e, t, hp) = q.iter(world).next()?;
    let (pos, hp) = (t.translation.truncate(), hp.map(|h| h.hp));
    let observed = all_observed(world, e)
        .into_iter()
        .filter(|(name, _)| *name != "Player")
        .filter_map(|(name, v)| Some((name.to_string(), literal(&v)?)))
        .collect();
    Some(FinalState { pos, hp, observed })
}

/// Littéral Rhai d'une valeur simple (booléen, entier, chaîne) ; `None` sinon.
fn literal(v: &Dynamic) -> Option<String> {
    if let Ok(b) = v.as_bool() {
        return Some(b.to_string());
    }
    if let Ok(i) = v.as_int() {
        return Some(i.to_string());
    }
    v.clone().into_string().ok().map(|s| format!("{s:?}"))
}
