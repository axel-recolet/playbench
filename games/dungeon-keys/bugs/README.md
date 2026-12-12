# Bugs réintroduits (critère de validation de l'exploration)

Les 4 bugs trouvés à la main dans Dungeon Keys, corrigés au commit 62e0de1, à
réappliquer pour vérifier que `explore` les retrouve seul :

- `tous_les_bugs.patch` : trous entre les sols, chute infinie, caisse hors salle,
  joueur coincé (mur de 200 px en salle 3).
- `caisse_blocage.patch` : seulement la caisse hors salle et le joueur coincé (les
  trous masquent les autres bugs : on tombe avant).

```
git apply games/dungeon-keys/bugs/tous_les_bugs.patch   # puis git checkout -- games/dungeon-keys/src
```

- `ennemi_accelere.patch` : l'ennemi de la salle 4 accélère de 25 % à chaque demi-tour
  (téléporté entre ses bornes vers la frame 900). Bug inconnu des scénarios, utilisé pour le
  playtest à l'aveugle via MCP (`docs/playtests/2026-12-12-aveugle.md`) : trouvé par l'agent.

- `porte_sautable.patch` : la porte nord redevient haute de 120 px et se saute sans la
  clé (bug du playtest à l'aveugle, raté par l'agent). `scenarios/10_explore_lock.rhai`
  (invariant de progression + `explore` depuis `room2/key_side`) le trouve avec la
  graine 1 sur 4.

- `porte_refermee.patch` : la porte consomme la clé, et toute mort la referme sans rendre
  la clé ; mourir entre la porte et `checkpoint_mid` bloque la partie (x=1424). Bug de
  séquence nouveau, décrit nulle part dans la doc, pour le playtest n°3
  (`docs/playtests/2026-12-12-aveugle-3.md`).
