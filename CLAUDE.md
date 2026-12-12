# Playbench

Banc de playtest pour agents IA sur des jeux Bevy. L'agent écrit des **scénarios en Rhai**
(Code Mode), Playbench les exécute de façon **déterministe** dans le jeu et renvoie un
**rapport court** (assertions, événements, captures clés).

## Vision
- bevy_brp_mcp couvre déjà l'inspection bas niveau (entités, composants, capture, clavier).
- Playbench couvre ce qui manque : **jouer, vérifier, rejouer**.
- Surface MCP minuscule, l'essentiel passe par des scripts.

## Architecture
- `crates/playbench` : plugin Bevy.
  - temps déterministe (pas-à-pas, pause, accélération)
  - injection d'entrées virtuelles
  - état sémantique (composants annotés `#[derive(Observable)]` → résumé lisible)
  - moteur Rhai + API de scénario
  - journal d'événements et rapport JSON
  - vue ASCII : `ascii(cols, rows)` (sprites 2D → grille de caractères), vue
    automatique `fail_view` au premier échec
  - replay : `--record` enregistre les actions (`VirtualInput`) à chaque tick → script Rhai
  - côté jeu : `#[derive(Observable)]` (`#[observe(skip)]` pour masquer un champ)
    puis `app.observe::<T>()` pour l'enregistrer ; lisible en Rhai via `.get("T")`.
    Ressources : `app.observe_resource::<T>()`, lues par `resource("T")`.
  - une frame de scénario = un pas fixe du jeu (`Time<Fixed>`, 64 Hz par défaut).
- `crates/playbench-derive` : proc-macro `#[derive(Observable)]`.
- `crates/playbench-mcp` : serveur MCP (stdio) qui pilote le jeu via un canal local.
  Outils : `run_script`, `get_api_docs`, `snapshot`, `screenshot`.
- `games/dungeon-keys` : jeu test 2D (puzzle-plateformer à clés). Chaque salle teste une
  fonctionnalité de l'outil. Ce n'est PAS un produit : il sert à stresser Playbench.
- `games/orchard` : second jeu test (vue de dessus, cueillette), sans plateformes, portes
  ni salles : vérifie que l'API ne dépend pas de Dungeon Keys. Scénarios dans
  `games/orchard/scenarios/`.
- `games/breakout` : exemple officiel de Bevy (non écrit par nous), branché en quelques
  lignes marquées « Playbench » ; frictions et bug trouvé dans `games/breakout/FRICTIONS.md`.
- `games/rpg-externe` : RPG open source (MIT, 5 400 lignes) non vendu dans le dépôt :
  `fetch.sh` le récupère et applique `playbench.patch` ; frictions dans `FRICTIONS.md`.
- Brancher un jeu : `let pb = PlaybenchPlugin::from_args(std::env::args());` puis
  `app.add_plugins(playbench::default_plugins(pb.headless())).add_plugins(pb)` (jeu qui
  configure déjà ses plugins : `pb.plugins(DefaultPlugins.set(…))`) ; les
  actions nommées comme des `KeyCode` pressent les touches (pas de couche d'actions).
- `scenarios/` : scénarios Rhai, qui servent aussi de tests de non-régression (tous
  exécutés par `cargo test`, test `tous_les_scenarios_passent`).

## Conventions
- Rust édition 2024, `cargo clippy -- -D warnings` propre.
- Déterminisme d'abord : aucun `Time<Real>` dans la logique de jeu, RNG à graine fixe.
- Toute nouvelle fonction de l'API Rhai doit être documentée dans `docs/api.md`
  (la doc est générée pour l'agent : elle doit rester exacte).
- Les rapports doivent rester courts : un agent les lit dans son contexte.
- Commentaires et docs en français, identifiants en anglais.
- TDD : red (test qui échoue), green (code minimal qui passe), refactor (nettoyer, tests au vert).
- Fichiers et fonctions courts : viser < 300 lignes par fichier et < 40 lignes par fonction ;
  au-delà, découper.

## Commandes utiles
- `cargo run -p dungeon-keys` : lancer le jeu
- `cargo run -p dungeon-keys -- --playbench scenarios/01_jump.rhai` : exécuter un scénario
- `cargo run -p orchard -- --playbench games/orchard/scenarios/01_harvest.rhai` : second jeu
- `cargo run -p breakout -- --playbench games/breakout/scenarios/01_explore.rhai` : jeu tiers
- `cargo run -p dungeon-keys -- --record scenarios/rec.rhai` : jouer au clavier et écrire
  le script de replay à la fermeture
- `cargo run -p playbench-mcp` : lancer le serveur MCP (stdio, rmcp). Chaque `run_script`
  lance un processus du jeu : commande `$PLAYBENCH_GAME`
  (défaut `cargo run -q -p dungeon-keys --`), rapport écrit dans `$PLAYBENCH_REPORT`.

## Feuille de route
Mesure du succès : **Playbench trouve des bugs qu'un humain aurait trouvés en jouant**.
Leçon fondatrice : dans Dungeon Keys, tous les scénarios écrits par l'agent passaient
alors que le niveau était cassé (trous, chute infinie, caisse hors salle, joueur coincé) ;
c'est un humain qui a trouvé ces bugs en jouant. Un scénario ne vérifie que ce que son
auteur pense à tester.

### Fait
- [x] `walk_to` en 2D, contrat `world.rs` détaché du jeu (`Health`, `Inventory`,
  `StandingOn`… vivent dans les jeux, lus via `get(comp)`)
- [x] Vue ASCII 2D `ascii(cols, rows)` et vue automatique `fail_view` au premier échec

### 1. Découvrir des bugs sans scénario
1. [x] Invariants : règles déclarées une fois et vérifiées à chaque frame (ex.
   `invariant("au-dessus du vide", || player().pos().y > -100.0)`) ; la première
   violation est rapportée avec sa frame et une vue ASCII
2. [x] Exploration à graine fixe : entrées aléatoires déterministes (avec biais :
   avancer, sauter) sous invariants ; détecte chutes, blocages (position immobile
   malgré les entrées), morts répétées ; produit le script de replay minimal du cas
3. [x] Critère de validation : l'exploration retrouve seule les 4 bugs de Dungeon Keys
   (patchs dans `games/dungeon-keys/bugs/`) : trous et chute infinie (invariant « au-dessus
   du vide »), joueur coincé (« aucune nouvelle zone », 8/8 graines), caisse hors salle
   (invariant `entities_with("Crate")`, 6/6 graines, segments de 120 frames). Fin du
   niveau : option `goal` d'`explore` (sinon signalée « bloqué ») ; `scenarios/09_explore_goal.rhai`.

### 2. Des tests de non-régression qui survivent aux changements
4. [x] Replays : servent à reproduire un bug, pas de test de non-régression ; ne plus
   générer d'assertions exactes sur tout l'état final (position, `RespawnAt`…), seulement
   ce que l'humain marque comme attendu

### 3. Marcher sur un vrai jeu (avant la comparaison de rapports : revue du 2026-12-05)
6. [x] Vue ASCII basée sur l'`Aabb` de Bevy (sprites texturés, meshes) au lieu de
   `Sprite::custom_size` ; repli si le rendu est absent
7. [x] Brancher Playbench sur un jeu Bevy existant qu'on n'a pas écrit ; noter chaque
   friction du contrat (un seul `Player`, entités nommées, couche d'actions, `Time<Real>`).
   Breakout : 11 frictions (8 corrigées), un vrai bug trouvé (balle sous la raquette)
8. [x] Requêtes multi-entités : `entities_with("Comp")`

### 3 bis. Méthode de testeur pour l'agent
- [x] `docs/methode.md` (instructions MCP + `get_api_docs`) : contourner les prérequis,
  ordre inattendu, limites, respawn ; recette invariant + `explore` validée sur la porte
  sautable (`bugs/porte_sautable.patch`, `scenarios/10_explore_lock.rhai`)
- [ ] Mesurer : rejouer le playtest à l'aveugle (porte sautable) avec la méthode

### 4. Plus tard, si un scénario en a besoin
5. [ ] Comparaison de rapports : diff court entre deux exécutions d'un scénario (aucun usage réel pour l'instant)

### 5. 3D (seulement avec un jeu test 3D)
9. [ ] Requêtes sémantiques d'abord : sol sous le joueur, ligne de vue, entités dans un rayon
10. [ ] Vue ASCII de dessus en coupe (tranche autour de la hauteur du joueur), hauteur
    en chiffres `0`–`9` ; pas de triple projection (coûteuse, aplatit les étages,
    caractères non carrés) ; PNG pour le rendu

### Plus tard (outillage)
- [ ] CI (GitHub Actions) : retirée car trop lente ; dépôt en SHA-256, donc checkout
  manuel (`actions/checkout` ne le gère pas)
- [ ] Publier les crates : doc, exemples, `cargo publish`

## Revue critique
À la fin de chaque point de la feuille de route (et avant d'en commencer un), ou sur
`/critique` : relire la mesure du succès ci-dessus et répondre honnêtement, en 10 lignes
au plus :
- Qu'est-ce que ce travail a permis de trouver ou d'empêcher comme bug réel ?
- Qu'est-ce qui a été trouvé par un humain et que l'outil aurait dû trouver ?
- Le prochain point est-il toujours le plus utile ? Sinon, réordonner la feuille de route.
- Une fonctionnalité existe-t-elle sans usage réel dans un scénario ? La retirer ou l'utiliser.
Ne pas complaire : si le projet dérive, le dire et proposer la correction.
