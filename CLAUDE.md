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
  - replay : `--record` enregistre les actions (`VirtualInput`) à chaque tick → script Rhai
  - côté jeu : `#[derive(Observable)]` (`#[observe(skip)]` pour masquer un champ)
    puis `app.observe::<T>()` pour l'enregistrer.
- `crates/playbench-derive` : proc-macro `#[derive(Observable)]`.
- `crates/playbench-mcp` : serveur MCP (stdio) qui pilote le jeu via un canal local.
  Outils : `run_script`, `get_api_docs`, `snapshot` (faits) ; `screenshot` (prévu).
- `games/dungeon-keys` : jeu test 2D (puzzle-plateformer à clés). Chaque salle teste une
  fonctionnalité de l'outil. Ce n'est PAS un produit : il sert à stresser Playbench.
- `scenarios/` : scénarios Rhai, qui servent aussi de tests de non-régression.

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
- `cargo run -p dungeon-keys -- --record scenarios/rec.rhai` : jouer au clavier et écrire
  le script de replay à la fermeture
- `cargo run -p playbench-mcp` : lancer le serveur MCP (stdio, rmcp). Chaque `run_script`
  lance un processus du jeu : commande `$PLAYBENCH_GAME`
  (défaut `cargo run -q -p dungeon-keys --`), rapport écrit dans `$PLAYBENCH_REPORT`.

## Feuille de route
1. [ ] Outil MCP `screenshot` (`snapshot` fait)
2. [ ] Captures clés dans le rapport (sur assertion échouée ou appel explicite)
3. [ ] Rapports plus compacts : agréger les événements répétés, plafonner la taille
4. [ ] Exécuter `scenarios/` en CI comme tests de non-régression
5. [ ] Brancher Playbench sur un second jeu pour valider l'API hors de Dungeon Keys
6. [ ] Publier les crates : doc, exemples, `cargo publish`
