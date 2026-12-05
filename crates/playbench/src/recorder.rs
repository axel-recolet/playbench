//! Enregistreur : note les actions tenues (`VirtualInput`) à chaque tick fixe et,
//! à la sortie du jeu (`AppExit`), écrit le script de replay.

use crate::input::VirtualInput;
use crate::record::{FinalState, Recording, to_script};
use crate::observe::all_observed;
use crate::world::{Player, SpawnPoint};
use rhai::{Array, Dynamic, Map};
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
    keys: Option<Res<ButtonInput<KeyCode>>>,
    players: Query<&Transform, With<Player>>,
    points: Query<(&Name, &Transform), With<SpawnPoint>>,
) {
    let Some(player) = players.iter().next() else { return };
    if rec.ticks.is_empty() {
        let at = player.translation.truncate();
        let point = points.iter().find(|(_, t)| t.translation.truncate() == at);
        rec.spawn = point.map_or(String::new(), |(n, _)| n.as_str().into());
    }
    rec.ticks.push(input.held.clone());
    rec.keys.push(keys.map_or(vec![], |k| k.get_pressed().filter_map(key_name).collect()));
}

/// Nom d'une touche rejouable (variante simple de `KeyCode`, ex. `"ArrowLeft"`).
fn key_name(k: &KeyCode) -> Option<String> {
    use bevy::reflect::enums::Enum;
    let name = k.variant_name();
    crate::keyboard::key_code(name).map(|_| name.to_owned())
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
    let mut q = world.query_filtered::<(Entity, &Transform), With<Player>>();
    let (e, t) = q.iter(world).next()?;
    let pos = t.translation.truncate();
    let observed = all_observed(world, e)
        .into_iter()
        .filter(|(name, _)| *name != "Player")
        .filter_map(|(name, v)| Some((name.to_string(), literal(&v)?)))
        .collect();
    Some(FinalState { pos, observed })
}

/// Littéral Rhai d'une valeur : booléen, entier, chaîne, ou tableau / map de
/// telles valeurs (clés triées) ; `None` sinon (ex. flottant, unit).
fn literal(v: &Dynamic) -> Option<String> {
    if let Some(items) = v.read_lock::<Array>() {
        let items: Option<Vec<String>> = items.iter().map(literal).collect();
        return Some(format!("[{}]", items?.join(", ")));
    }
    if let Some(map) = v.read_lock::<Map>() {
        let fields = map.iter().map(|(k, v)| Some(format!("{k:?}: {}", literal(v)?)));
        let mut fields: Vec<String> = fields.collect::<Option<_>>()?;
        fields.sort();
        return Some(format!("#{{{}}}", fields.join(", ")));
    }
    if let Ok(b) = v.as_bool() {
        return Some(b.to_string());
    }
    if let Ok(i) = v.as_int() {
        return Some(i.to_string());
    }
    v.clone().into_string().ok().map(|s| format!("{s:?}"))
}
