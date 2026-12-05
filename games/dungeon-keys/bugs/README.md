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
