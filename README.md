# Playbench

Banc de playtest pour agents IA sur des jeux [Bevy](https://bevyengine.org).

L'agent écrit des **scénarios en [Rhai](https://rhai.rs)**, Playbench les exécute de façon
**déterministe** dans le jeu et renvoie un **rapport court** (assertions, événements,
captures clés). Là où les outils d'inspection bas niveau (comme `bevy_brp_mcp`) lisent
entités et composants, Playbench sert à **jouer, vérifier, rejouer**.

```rhai
// Salle 1 : le saut atteint-il la plateforme B ?
spawn_player("room1/start");
press("right", 60);
press("jump", 1);
step(30);
assert(player().get("StandingOn") == "B", "le joueur doit atterrir sur B");
```

## Fonctionnalités

- **Temps déterministe** : pas-à-pas, pause, accélération ; aucune dépendance à l'horloge réelle.
- **Entrées virtuelles** : `press`, `hold`, injectées tick par tick.
- **État sémantique** : `#[derive(Observable)]` sur vos composants donne un résumé lisible
  (`snapshot()`) et une valeur typée lisible en script (`player().get("Stats").hp`).
- **Rapport JSON** court, pensé pour tenir dans le contexte d'un agent.
- **Replay** : jouez au clavier avec `--record`, Playbench écrit le script Rhai équivalent.
- **Serveur MCP** : outils `run_script`, `get_api_docs`, `snapshot` et `screenshot`.

## Structure

| Dossier | Rôle |
|---|---|
| `crates/playbench` | Plugin Bevy : temps, entrées, moteur Rhai, rapport, replay |
| `crates/playbench-derive` | Proc-macro `#[derive(Observable)]` |
| `crates/playbench-mcp` | Serveur MCP (stdio) qui pilote le jeu |
| `games/dungeon-keys` | Jeu test 2D ; chaque salle stresse une fonctionnalité |
| `games/orchard` | Second jeu test (vue de dessus) : l'API ne dépend pas de Dungeon Keys |
| `scenarios/` | Scénarios Rhai, aussi tests de non-régression |
| `docs/api.md` | Référence de l'API de scénario |

## Intégrer Playbench à un jeu

```rust
use playbench::prelude::*;

#[derive(Component, Observable)]
struct Stats {
    hp: u32,
    #[observe(skip)]
    internal: u8,
}

app.add_plugins(PlaybenchPlugin {
    scenario: Some("scenarios/01_jump.rhai".into()), // ou None pour jouer normalement
    ..default()
})
.observe::<Stats>();
```

Règle d'or : pas de `Time<Real>` dans la logique de jeu, RNG à graine fixe.

## Utilisation

```sh
# Lancer le jeu test
cargo run -p dungeon-keys

# Exécuter un scénario
cargo run -p dungeon-keys -- --playbench scenarios/01_jump.rhai

# Jouer au clavier et enregistrer le replay à la fermeture
cargo run -p dungeon-keys -- --record scenarios/rec.rhai

# Serveur MCP
cargo run -p playbench-mcp
```

Le serveur MCP lance un processus du jeu à chaque `run_script` :
- `PLAYBENCH_GAME` : commande du jeu (défaut `cargo run -q -p dungeon-keys --`) ;
- `PLAYBENCH_REPORT` : chemin du rapport JSON.

## Licence

Double licence, au choix : [MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE).
