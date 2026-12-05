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
- `crates/playbench-derive` : proc-macro `#[derive(Observable)]`.
- `crates/playbench-mcp` : serveur MCP (stdio) qui pilote le jeu via un canal local.
  Outils : `run_script`, `get_api_docs`, `snapshot`, `screenshot`.
- `games/dungeon-keys` : jeu test 2D (puzzle-plateformer à clés). Chaque salle teste une
  fonctionnalité de l'outil. Ce n'est PAS un produit : il sert à stresser Playbench.
- `games/orchard` : second jeu test (vue de dessus, cueillette), sans plateformes, portes
  ni salles : vérifie que l'API ne dépend pas de Dungeon Keys. Scénarios dans
  `games/orchard/scenarios/`.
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
- `cargo run -p dungeon-keys -- --record scenarios/rec.rhai` : jouer au clavier et écrire
  le script de replay à la fermeture
- `cargo run -p playbench-mcp` : lancer le serveur MCP (stdio, rmcp). Chaque `run_script`
  lance un processus du jeu : commande `$PLAYBENCH_GAME`
  (défaut `cargo run -q -p dungeon-keys --`), rapport écrit dans `$PLAYBENCH_REPORT`.

## Feuille de route
Priorité au développement de l'outil (API, jeux test) ; l'outillage vient après.

### Développement
1. [x] `walk_to` en 2D : deux axes à la fois (`left`/`right`, `up`/`down`), chaque axe
   s'arrête seul ; utilisé dans Orchard (`02_walk_to.rhai`)
2. [x] Contrat restant : `Health` et `Inventory` vivent dans les jeux ; `hp()`/`has()`
   remplacés par `get("Health").hp` et `get("Inventory").contains(item)`
3. [ ] Requêtes multi-entités : ex. `entities_with("Comp")` pour vérifier un ensemble
   (toutes les pommes ramassées, tous les ennemis morts)
4. [ ] Exploration à graine fixe : entrées aléatoires déterministes pour chercher des
   blocages ou plantages, avec script de replay du cas trouvé
5. [ ] Comparaison de rapports : diff court entre deux exécutions d'un scénario
6. [x] Contrat `world.rs` détaché du plateformer : `StandingOn`, `Door`, `InRoom` vivent
   dans Dungeon Keys ; les scénarios les lisent via `get(comp)` (composants observables)
7. [ ] Vues ASCII en 3D : plusieurs projections du monde (dessus X/Z, côté X/Y,
   face Z/Y) à partir des `Aabb` des meshes ; à faire avec un jeu test 3D

### Plus tard (outillage)
- [ ] CI (GitHub Actions) : retirée car trop lente ; dépôt en SHA-256, donc checkout
  manuel (`actions/checkout` ne le gère pas)
- [ ] Publier les crates : doc, exemples, `cargo publish`
