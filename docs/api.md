# API de scénario (Rhai)

Doc destinée à l'agent : elle doit rester exacte et à jour.
Exécution : `cargo run -p dungeon-keys -- --playbench scenario.rhai` (sans fenêtre ;
ajouter `--window` pour voir). Le jeu n'avance que lorsque le scénario le demande.

## Temps
- `step(frames)` : avance de N frames (60 frames = 1 s), sans entrée.

## Entrées
- `press(action, frames)` : maintient une action pendant N frames, **en avançant
  le temps** de N frames, puis la relâche. Actions : `"left"`, `"right"`, `"jump"`.

## Monde
- `spawn_player(spawn_point)` : fait apparaître le joueur au point nommé
  (ex. `"room1/start"`). Erreur si le point n'existe pas.
- `player()` → `.pos()` : map `#{x, y}` (flottants, centre du joueur, y vers le haut)
- `player()` → `.on_platform(name)` : vrai si le joueur se tient sur la plateforme nommée.

## Vérifications
- `assert(cond, message)` : enregistre une assertion dans le rapport (n'arrête pas le script).

## Rapport
- JSON dans `target/playbench/report.json` : `scenario`, `passed`, `frames`,
  `assertions[]` (`frame`, `expr` = message, `ok`), `events[]` (`script_error`).
- stdout : `PASS|FAIL scénario (N frames, ok/total assertions)` + une ligne par échec.
- Code de sortie non nul si une assertion échoue ou si le script plante.

## Pas encore implémenté
`walk_to`, `player().hp()`, `.has(item)`, `.room()`, `door(name)`, `entity(name)`,
action `"interact"`.
