# Méthode de chasse aux bugs

Un scénario ne vérifie que ce que son auteur pense à tester. Un testeur humain, lui,
**essaie de casser les règles**. Avant d'écrire des scénarios qui confirment que le jeu
marche, cherche ce qui ne devrait pas être possible :

1. **Inventaire des règles.** `snapshot()` liste entités nommées et points d'apparition.
   Pour chaque verrou (porte, levier, ennemi, mur, zone), écris la règle qu'il impose
   en une phrase : « on ne passe pas X sans Y ».
2. **Contournement de prérequis.** Pour chaque règle, un `invariant` puis une `explore`
   qui part **juste avant le verrou, sans le prérequis** (`spawn_player` sur le point
   le plus proche ; plusieurs graines, `stall: 0`). Ex. :
   `invariant("pas de porte sans clé", || player().pos().x < door_x || player().get("Inventory").contains("key_red"));`
   Puis essaie à la main : sauter par-dessus, longer le haut, pousser un objet contre.
3. **Ordre inattendu.** Faire les étapes dans le désordre, revenir en arrière après
   avoir ouvert, utiliser deux fois, ramasser puis mourir.
4. **Limites.** Hauteur et longueur de saut contre chaque mur et trou ; coins et bords
   de plateformes ; rester longtemps au même endroit (ennemis, minuteries).
5. **Mort et respawn.** Mourir partout (piques, chute, ennemi) : point de réapparition,
   état conservé ou perdu (clés, portes, objets poussés), morts en boucle.
6. **Invariants génériques** sous `explore` : au-dessus du vide, objets dans leur
   zone (`entities_with`), PV dans leurs bornes.

Rapporte chaque bug avec le script minimal qui le reproduit (événement `replay`).
