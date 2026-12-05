//! Enregistreur : note les actions tenues (`VirtualInput`) à chaque tick fixe et,
//! à la sortie du jeu (`AppExit`), écrit le script de replay.

use crate::input::VirtualInput;
use crate::record::{FinalState, Recording, to_script};
use crate::world::{Health, InRoom, Player, SpawnPoint};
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
    let mut q = world.query_filtered::<(&Transform, Option<&Health>, Option<&InRoom>), With<Player>>();
    let (t, hp, room) = q.iter(world).next()?;
    Some(FinalState {
        pos: t.translation.truncate(),
        hp: hp.map(|h| h.hp),
        room: room.map(|r| r.0.clone()),
    })
}
