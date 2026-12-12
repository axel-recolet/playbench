# Frictions : brancher Playbench sur Breakout (exemple officiel de Bevy)

Jeu non écrit par nous (`examples/games/breakout.rs` de Bevy 0.17.3), branché avec le
moins de changements possible : les lignes marquées « Playbench » dans `src/main.rs`.

| # | Friction | Coût côté jeu | Correction Playbench |
|---|----------|---------------|----------------------|
| 1 | Pas de mode sans fenêtre : `MinimalPlugins` ne suffit pas (sons, meshes, UI) | 10 lignes de configuration | **corrigée** : `default_plugins(headless)` + `PlaybenchPlugin::from_args` (2 lignes) |
| 2 | Entrées lues sur `ButtonInput<KeyCode>`, Playbench n'injectait que `VirtualInput` | une couche d'actions (Dungeon Keys l'a écrite) | **corrigée** : `press("ArrowLeft", n)` presse la touche |
| 3 | Pas de composant `Player` : `player()` échoue | `#[require(Player)]` sur la raquette (1 ligne) | acceptable |
| 4 | Entités sans `Name` (balle, briques) invisibles pour `entities_with` | `derive(Observable)` + `observe::<T>()` (2 lignes par composant) | **corrigée** : entités sans nom incluses |
| 5 | Ressources (`Score`) illisibles depuis Rhai | `derive(Observable)` + `observe_resource::<Score>()` (2 lignes) | **corrigée** : `resource("Score")` ; `scenarios/04_score.rhai` |
| 6 | Pas de vue ASCII : sprites dimensionnés par `Transform::scale`, pas `custom_size` | aucun | **corrigée** : taille × `scale`, meshes 2D, initiale du composant observé (`b=Ball`) ; plus de capture tentée sans GPU |
| 7 | Le pas fixe du jeu (64 Hz) est remplacé par celui de Playbench (60 Hz) | aucun | **corrigée** : une frame de scénario = un pas fixe du jeu (`Time<Fixed>`) ; Dungeon Keys fixe ses 60 Hz |
| 8 | Journaux bruyants sans fenêtre (rendu absent) | aucun | **corrigée** : masqués par `default_plugins(true)` |
| 10 | `--record` n'enregistrait que `VirtualInput` (replay vide) et écrivait `spawn_player("spawn")` sans point d'apparition | aucun | **corrigée** : touches enregistrées si aucune action, pas de `spawn_player` sans point |
| 11 | `main` ignorait l'`AppExit` : un scénario en échec sortait avec le code 0 | `fn main() -> AppExit` (1 ligne) | acceptable ; nécessaire pour `cargo test` |
| 9 | `explore` suppose un joueur qui découvre l'espace : la raquette fait des allers-retours | `stall: 0` dans le scénario | à documenter (fait) |

Les changements d'API Bevy 0.17 → 0.20 (`bevy::shape`, `FontSize::Px`) et le retrait
du module `stepping` de l'exemple ne sont pas des frictions Playbench.

## Gameplay ajouté : 3 vies

L'exemple de Bevy n'a pas de défaite (mur en bas). Ajouté, lignes marquées « Gameplay
ajouté » : pas de mur en bas, `Lives` (3) sur la raquette, une balle sous l'arène coûte
une vie et repart du centre, plus de balle à 0 vie ; vies affichées après le score.
Vérifié par `scenarios/03_vies.rhai`.

Effet sur l'exploration : l'aléatoire perd ses 3 vies en quelques secondes et n'atteint
plus le bug. Le scénario 02 utilise un bot (la raquette suit la balle, décalage
pseudo-aléatoire à graine fixe) : bug retrouvé sur 5 graines sur 8.

## Bug trouvé

**La balle passe sous la raquette** (`scenarios/02_bug_balle_sous_raquette.rhai`,
échoue tant que le bug existe ; `cargo test -p breakout` vérifie qu'il échoue). Quand la raquette, en se déplaçant, heurte la balle par
le côté, `check_for_collisions` ne réfléchit que la vitesse en x : la balle continue de
descendre et passe sous la raquette. Sans défaite, elle y restait coincée plus de 100
frames ; avec les vies, **elle est perdue** (une vie de moins dans les 70 frames).
Trouvé par l'invariant « balle pas enfoncée dans la raquette » sous `explore` (7 graines
sur 10, jeu sans défaite), puis avec le bot (5 graines sur 8, jeu avec vies).

Jouer : `cargo run -p breakout` (flèches gauche/droite). Enregistrer une partie : `cargo run -p breakout -- --record games/breakout/scenarios/rec.rhai`.
