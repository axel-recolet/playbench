# Frictions : Playbench sur un RPG open source de taille moyenne

Jeu : chapitre 9 de *The Impatient Programmer's Guide to Bevy and Rust*
(github.com/jamesfebin/ImpatientProgrammerBevyRust, commit `37b5849`, **licence MIT**).
RPG vue de dessus, Bevy 0.20, ~5 400 lignes, 58 fichiers : carte procédurale de 241 × 171
tuiles générée en tâche de fond (~120 000 entités), personnages animés par atlas, deux
ennemis à IA, combat à distance, PV, ramassage, pause, game over et redémarrage.
Choisi parce qu'il n'est pas écrit pour Playbench, compile avec la même version de Bevy,
et contient des systèmes absents de nos jeux (chargement asynchrone, atlas, états).

**Pas vendu dans le dépôt** (31 Mo d'assets pour le livre entier) : `./fetch.sh` le
récupère au commit testé et applique `playbench.patch`. Puis, dans `jeu/` :
`BEVY_ASSET_ROOT=$PWD cargo run -- --playbench ../scenarios/01_charge.rhai`.

## Coût d'intégration
`playbench.patch` : **7 fichiers, 35 lignes ajoutées, 7 modifiées**, toutes marquées
« Playbench ». Dont 12 lignes d'`Observable` écrit à la main pour l'inventaire et 3 pour
une graine fixe. Le strict minimum (jouer, lire PV et ennemis) : ~10 lignes.

| # | Friction | Coût côté jeu | Correction Playbench |
|---|----------|---------------|----------------------|
| 1 | Le jeu configure ses plugins (`DefaultPlugins.set(WindowPlugin{…})`) : `default_plugins(headless)` ne s'applique pas, sa fenêtre plein écran écraserait le mode sans fenêtre | aucun après correction | **corrigée** : `pb.plugins(DefaultPlugins.set(…))` (ou `playbench::adapt`) applique le mode sans fenêtre après la configuration du jeu |
| 2 | `snapshot()` vide : joueur et ennemis n'ont pas de `Name` (déjà vu pour `entities_with` sur Breakout, pas pour `snapshot`) | aucun | **corrigée** : entités sans nom listées `player` / `#index` si elles portent un composant observé |
| 3 | Vue ASCII remplie de `@` : un sprite d'atlas prenait la taille de toute la planche (joueur de 1 000 px) | aucun | **corrigée** : taille de la case d'atlas |
| 4 | Ennemis invisibles en ASCII : sans nom et plus grands que 32 px, ils devenaient `#` | aucun | **corrigée** : un composant observé donne sa lettre quelle que soit la taille |
| 5 | Vue ASCII inutile en vue de dessus : le sol est fait de tuiles, tout est `#`, arbres et eau indiscernables du sol | il faudrait exposer la carte de collision | **ouverte** : l'ASCII suppose un jeu de profil (sol = obstacle). À ne traiter que si un playtest en a besoin |
| 6 | Chargement asynchrone (carte en tâche de fond, ~8 s) : le pas-à-pas va plus vite que la tâche, le joueur apparaît après **3 700 à 5 000 frames selon la machine** | `wait_until(…, 100000)` dans chaque script | **ouverte** : seule la frame d'arrivée varie ; ensuite tout est reproductible (vérifié : deux exécutions, états identiques) |
| 7 | Carte aléatoire (`RngMode::RandomSeed`) : pas de replay possible | graine fixe (3 lignes) | acceptable (règle « RNG à graine fixe » du contrat) |
| 8 | `derive(Observable)` ne gère ni `HashMap` ni les enums (`Inventory`, `ItemKind`) | `impl Observable` à la main (12 lignes) | acceptable ; à revoir si un autre jeu bute dessus |
| 9 | Doc et instructions MCP écrites pour Dungeon Keys (`spawn_player("room1/start")`, actions `left/jump`) ; pas de `frame()` pour savoir où on en est | aucun | doc des actions corrigée ; le reste ouvert |
| 10 | Logique dans `Update` avec `Res<Time>` (pas de `FixedUpdate`) | aucun | rien à faire : le temps virtuel avance d'un pas fixe par frame, c'est déterministe |
| 11 | Assets cherchés à côté de l'exécutable hors `cargo run` | `BEVY_ASSET_ROOT` | non Playbench |

Ce que ça révèle : 4 des 11 frictions étaient des **défauts de Playbench** (1–4) que nos
trois jeux ne pouvaient pas montrer, parce qu'ils ont été écrits ou adaptés pour lui
(noms partout, sprites de couleur, pas de chargement). Les deux ouvertes (5, 6) touchent
au cœur : la vue ASCII et le modèle « une frame = un pas » supposent un jeu de profil
qui démarre tout de suite.

## Playtest à l'aveugle (3 agents, méthode, dépôt caché, ~20 à 35 appels chacun)
Détail : `docs/playtests/2026-12-12-rpg-externe.md`. Deux vrais bugs du jeu, vérifiés dans le code :
- **R après un game over ne remet pas l'inventaire à zéro et les plantes ramassées ne
  reviennent pas** (`cleanup_game_world` ignore `Inventory` et les plantes) : 1 agent sur 3.
- **Changer de personnage (1–6) garde les PV de l'ancien** ; le nouveau maximum
  n'arrive qu'après une mort (`switch_character` ne touche pas `Health`) : 1 agent sur 3.

Nouvelles frictions : 12. `explore` s'arrête sur « aucun joueur » quand le jeu retire le
joueur à sa mort (inutilisable ici, les 3 agents l'ont noté) ; 13. limite de complexité
Rhai trop basse pour une fonction avec boucle et `if` (2/3) ; 14. chargement de 3 700 à
17 000 frames selon la charge de la machine (3/3 l'ont pris pour un bug du jeu).
