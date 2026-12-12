# API de scénario (Rhai)

Doc destinée à l'agent : elle doit rester exacte et à jour.
Exécution : `cargo run -p dungeon-keys -- --playbench scenario.rhai` (sans fenêtre ;
ajouter `--window` pour voir). Le jeu n'avance que lorsque le scénario le demande.

Via MCP : `get_api_docs` renvoie cette page, `run_script(code)` exécute un scénario
dans un nouveau processus du jeu et renvoie le rapport JSON (ou la fin de stderr si
le jeu plante avant d'écrire le rapport). `snapshot(setup?)` exécute le script
`setup` (optionnel) puis `snapshot()`, et ne renvoie que le texte de l'état
(ou le rapport complet si le script échoue). `screenshot(setup?)` fait de même puis
renvoie une image PNG 1280×720 (jeu lancé avec `--window`, GPU requis).

Méthode de chasse aux bugs (contournements, ordre, limites, respawn) :
`docs/methode.md`, envoyée aussi comme instructions du serveur MCP et en tête de
`get_api_docs`.

## Temps
- `step(frames)` : avance de N frames sans entrée. Une frame = un pas fixe du jeu
  (`Time<Fixed>` : 64 Hz par défaut dans Bevy, Dungeon Keys 60 Hz).
- `wait_until(cond, max)` : avance frame par frame jusqu'à ce que la closure `cond`
  renvoie vrai (testée avant chaque frame) ; renvoie le nombre de frames attendues
  (0 si déjà vraie). Erreur si elle est encore fausse après `max` frames.
  Ex. : `wait_until(|| entity("enemy").pos().x > 2900.0, 300);`

## Entrées
- `press(action, frames)` : maintient une action pendant N frames, **en avançant
  le temps** de N frames, puis la relâche. Actions : celles du jeu (Dungeon Keys :
  `"left"`, `"right"`, `"jump"`, `"interact"`), sinon des touches (voir plus bas).
- `hold(actions, frames)` : comme `press`, mais maintient plusieurs actions à la fois
  (ex. `hold(["right", "jump"], 3)`).
- Jeux qui lisent le clavier directement (`ButtonInput<KeyCode>`) : une action nommée
  comme une variante de `KeyCode` (`"ArrowLeft"`, `"Space"`, `"KeyA"`…) presse cette
  touche tant qu'elle est tenue (`just_pressed` au premier frame). Deux appuis
  distincts doivent être séparés d'au moins une frame relâchée.
- `hold_until(actions, cond, max)` : maintient `actions` jusqu'à ce que la closure `cond`
  soit vraie, puis les relâche ; renvoie le nombre de frames. Erreur après `max` frames
  (actions relâchées quand même). Ex. : `hold_until(["up"], || player().get("Inventory").contains("apple"), 120);`

## Déplacement
- `walk_to(name)` : marche vers l'entité nommée, une frame à la fois, sur les deux axes
  en même temps (`"left"`/`"right"` et `"up"`/`"down"`, sans sauter). Chaque axe s'arrête
  quand le joueur atteint ou dépasse la cible sur cet axe, n'y progresse plus pendant
  une frame (ex. contre un mur, une porte verrouillée, ou axe vertical d'un plateformer
  sans action `"up"`), ou s'en éloigne (ex. respawn après une mort). `walk_to` se termine
  quand plus aucun axe n'avance, ou que la cible disparaît (ex. clé ou fruit ramassé).
  Erreur si l'entité n'existe pas au départ, ou si elle n'est pas atteinte en 600 frames.

## Monde
- `spawn_player(spawn_point)` : fait apparaître le joueur au point nommé
  (ex. `"room1/start"`). Erreur si le point n'existe pas. Les points disponibles
  sont les lignes `SpawnPoint` de `snapshot()`.
  Rappeler `spawn_player` remplace le joueur existant (un seul joueur à la fois) :
  pratique pour repartir d'un point entre deux essais.
- `player()` → `.pos()` : map `#{x, y}` (flottants, centre du joueur, y vers le haut)
- `player()` / `entity(name)` → `.get(comp)` : valeur du composant observable `comp`
  (son nom de type, tel qu'affiché par `snapshot()`), `()` s'il est absent de l'entité.
  Composant sans champ → `true` ; un seul champ → sa valeur ; plusieurs champs sans nom →
  tableau ; champs nommés → map. Une entité référencée vaut son nom (`()` si `None`),
  un `Vec2` une map `#{x, y}`. Erreur si aucun composant observé ne porte ce nom.
  Dans Dungeon Keys : `player().get("StandingOn") == "B"`, `player().get("InRoom") == "room6"`,
  `player().get("Health").hp == 3`, `player().get("Inventory").contains("key_red")`,
  `entity("door_north").get("Door").locked`.

- `entity(name)` → `.pos()` : map `#{x, y}` (flottants, centre) de l'entité nommée.
- `entity(name)` → `.cell()` : map `#{x, y}` (entiers) de sa case sur la grille
  (composant `Cell`, ex. caisses). Erreur si l'entité n'existe pas ou n'a pas de case.

## UI
- `entities_with(comp)` : tableau des entités portant le composant observé `comp` :
  nommées d'abord (triées par nom), puis sans nom (par identifiant). Mêmes méthodes que
  `entity`, plus `name()` (nom, ou identifiant comme `"12v0"`). Erreur si `comp` n'est
  pas observé. Ex. : `invariant("caisses dans la salle 3", || entities_with("Crate").all(|c| c.pos().x < 2800.0));`
- `ui_text(name)` : texte du nœud d'UI nommé (ex. `ui_text("hud/hp") == "PV 3"`).
  Erreur si le nœud n'existe pas ou n'a pas de texte.

## État sémantique
- `snapshot()` : texte compact, une ligne par entité nommée placée (`Transform`) ou
  portant un composant observable, triées par nom. Une entité sans composant observé
  (clé, piques, décor nommé) s'affiche avec sa seule position ; un point d'apparition
  porte `SpawnPoint`. Une entité sans nom s'appelle `player` (le joueur) ou `#index`
  (ex. `#1203`, ennemi sans nom ; l'index peut changer d'une exécution à l'autre).
  Renvoyé au script et ajouté au rapport (événement `snapshot`).
  Exemple :
  ```
  B pos=(200,100) Collider{size=(160,20) one_way=true}
  ground pos=(0,-10) Collider{size=(2000,20) one_way=false}
  key_red pos=(1500,40)
  room1/start pos=(0,16) SpawnPoint
  player pos=(200,126) Player Velocity((0,0)) StandingOn(B)
  ```
  Nombres arrondis à 2 décimales ; une entité référencée s'affiche par son nom ;
  une liste s'affiche `[a,b]` (ex. `Inventory([key_red])`).

- `resource(name)` : valeur de la ressource `name`, enregistrée côté jeu par
  `#[derive(Resource, Observable)]` puis `app.observe_resource::<T>()` ; même forme que
  `get` (ex. `resource("Score") == 3` pour `struct Score(usize)`). `()` si la ressource
  est absente, erreur si elle n'est pas observée.

## Vue ASCII
- `ascii(cols, rows)` : vue texte de la scène centrée sur le joueur, `cols` × `rows`
  caractères, 1 caractère = 16 px, ligne du haut = y le plus grand. Sans rendu ni fenêtre.
  Sprites et meshes 2D sont dessinés, à leur taille × `Transform::scale` (taille :
  `custom_size`, sinon la case d'atlas, sinon l'image, sinon 1 × 1 pour un sprite de
  couleur ; `Aabb` pour un `Mesh2d`) : `@` le joueur, la première lettre du nom (dernier
  segment après `/`) pour les petites entités (≤ 32 px) — à défaut de nom, celle du
  premier composant observé (`b=Ball`), quelle que soit la taille —, `#` pour les
  grandes ou anonymes (sols, murs). Une légende suit la grille
  (ex. `e=enemy k=key_red`). Renvoyée au script et ajoutée au rapport (événement `ascii`).
  Pseudo-vidéo : alterner déplacements et vues, ex.
  `for i in 0..5 { hold(["right"], 20); ascii(40, 8); }`.
- Vue automatique : à la première assertion échouée (ou erreur de script), une vue
  40 × 10 est ajoutée au rapport (événement `fail_view`) et à la fin du résumé
  (`vue à la frame N :`), s'il y a un joueur. Sans rendu ni fenêtre. La capture d'écran
  d'échec n'est tentée que si le rendu tourne vraiment (GPU, `--window`).

## Capture d'écran
- `screenshot(path)` : écrit une image PNG 1280×720 de la scène dans `path`. Nécessite le
  rendu (`--window`) ; sinon erreur. Le jeu est en pause pendant la capture : aucune
  frame n'est comptée. Ajoute l'événement `screenshot` (chemin) au rapport.
- Capture automatique : avec le rendu, la première assertion échouée écrit
  `fail_f<frame>.png` à côté du rapport (événement `screenshot`). Sans rendu, rien.

## Événements du jeu
Le jeu signale ses événements ; chacun est ajouté au rapport avec sa frame.
Dans Dungeon Keys : `death` (cause : nom du piège, `hp` ou `fall`), `respawn` (point de
réapparition), `checkpoint`, `room_enter` (salle), `victory` (levier).
- `events(kind)` : tableau des détails (chaînes) des événements de ce type, dans l'ordre
  (`[]` si aucun). Ex. : `events("death") == ["spikes"]`.
- `last_event(kind)` : détail du dernier événement de ce type, ou `()` si aucun.

## Vérifications
- `assert(cond, message)` : enregistre une assertion dans le rapport (n'arrête pas le script).
- `invariant(nom, cond)` : déclare une règle vérifiée **après chaque frame** jusqu'à la
  fin du script (pendant `step`, `press`, `wait_until`…). La première violation est
  enregistrée comme assertion ratée `"invariant : nom"` avec sa frame (et la vue
  `fail_view`) ; l'invariant est ensuite désactivé. Une erreur dans `cond` compte
  comme violation (message dans `detail`) : déclarer après `spawn_player`.
  Ex. : `invariant("au-dessus du vide", || player().pos().y > -250.0);`
  Idées d'invariants qu'un humain vérifie sans y penser : rester au-dessus du vide,
  objets dans leur zone (`entities_with`), et **progression** : on ne dépasse pas un
  verrou sans son objet, ex.
  `invariant("pas de porte sans clé", || player().pos().x < entity("door").pos().x || player().get("Inventory").contains("key"));`
- `print(x)` / `debug(x)` : ajoute un événement `print` au rapport (tronqué à 300
  caractères) ; c'est le canal de sortie libre du script, y compris via MCP.

## Exploration
- `explore(opts)` : joue des entrées aléatoires **déterministes** (même graine, même
  partie) sous les invariants déclarés, et s'arrête au premier problème :
  - violation d'invariant ;
  - joueur bloqué : aucune nouvelle case de 32 unités visitée depuis `stall` frames
    (immobile ou tournant en rond ; une mort relance le compteur). Peut aussi signaler
    un passage trop dur pour du hasard : regarder `fail_view` ; pour la fin du
    niveau, déclarer un `goal` ;
  - morts en boucle : `deaths` morts séparées de moins de 15 frames.
  Un problème est rapporté comme assertion ratée (avec `fail_view`) et un événement
  `"replay"` contient le script `hold(...)` qui le reproduit, à coller après le setup
  du scénario (seule une violation d'invariant y redevient une assertion).
  Options : `seed` (défaut 0), `frames` (budget, défaut 3600), `actions` (poids, requis,
  ex. `#{ right: 3, jump: 2, left: 1 }` ; chaque segment maintient 1 ou 2 actions
  pendant 1 à `segment` frames, défaut 120 ; des segments longs poussent les objets),
  `stall` (défaut 1200, 0 = ignorer), `deaths` (défaut 3,
  0 = ignorer), `goal` (closure vérifiée après chaque frame : vraie, l'exploration
  s'arrête sans problème, ex. `|| last_event("victory") == "lever"`).
  Renvoie `#{ frames, found, reached, replay }` (`reached` : `goal` atteint).
  L'exploration part de l'état courant : `spawn_player("point")` (ou une mise en place)
  avant `explore` la concentre sur une zone.
  Ex. : `assert(!explore(#{ seed: 1, frames: 1800, actions: #{ right: 3, jump: 2 } }).found, "rien trouvé");`

## Replay
`cargo run -p dungeon-keys -- --record scenarios/rec.rhai` ouvre le jeu : on joue au
clavier (un tick fixe par frame), et à la fermeture de la fenêtre le script de replay
est écrit. Il contient `spawn_player(point)` (si le joueur est apparu sur un point
d'apparition), les entrées compressées (`step` si rien n'est tenu, `press` pour une
action, `hold` pour plusieurs). Entrées enregistrées : les actions que le jeu recopie
dans `VirtualInput` ; s'il n'en recopie aucune (jeu qui lit le clavier directement,
comme Breakout), les touches pressées (`press("ArrowLeft", 12)`). Un replay **reproduit**, il
ne vérifie rien d'office : l'état final (position à 0,01 près, composants observés du
joueur à valeur simple) est proposé en assertions **commentées**, à décommenter pour ce
qui est réellement attendu.
Exemple :
```
spawn_player("room1/start");
step(12);
press("right", 58);
hold(["jump", "right"], 2);
// État final : décommenter ce qui est réellement attendu.
// assert(player().pos().x > 199.99 && player().pos().x < 200.01, "x final = 200");
// assert(player().get("InRoom") == "room1", "InRoom final");
```

## Rapport
- JSON dans `target/playbench/report.json` (ou `$PLAYBENCH_REPORT`) : `scenario`, `passed`, `frames`,
  `assertions[]` (`frame`, `expr` = message, `ok`), `events[]` (`frame`, `kind`, `detail` :
  événements du jeu, `script_error`, `snapshot`, `screenshot`, `print`). JSON compact, champs vides omis.
  Événements identiques consécutifs regroupés : `count` (répétitions) et `last_frame`.
  Au plus 100 événements : les plus anciens sont retirés et comptés dans `events_dropped`.
- stdout : `PASS|FAIL scénario (N frames, ok/total assertions)` + une ligne par échec ;
  en cas d'échec, aussi les 5 derniers événements du jeu (les snapshots n'y figurent pas).
- Code de sortie non nul si une assertion échoue ou si le script plante.
