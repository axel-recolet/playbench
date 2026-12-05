# API de scénario (Rhai)

Doc destinée à l'agent : elle doit rester exacte et à jour.

## Temps
- `step(frames)` : avance de N frames (60 frames = 1 s).

## Entrées
- `press(action, frames)` : maintient une action pendant N frames.
  Actions : `"left"`, `"right"`, `"jump"`, `"interact"`.
- `walk_to(target)` : déplacement automatique vers une entité nommée (pathfinding simple).

## Monde
- `spawn_player(spawn_point)`
- `player()` → `.pos()`, `.hp()`, `.on_platform(name)`, `.has(item)`, `.room()`
- `door(name)` → `.locked()`
- `entity(name)` → `.pos()`, `.exists()`

## Vérifications
- `assert(cond, message)` : enregistre une assertion dans le rapport.

## Rapport
JSON : `passed`, `frames`, `assertions[]`, `events[]` (morts, changements de salle, paniques).
