# Playtest à l'aveugle n°4 : un jeu qu'on n'a pas écrit (2026-12-12)

## Protocole
Jeu : RPG externe (`games/rpg-externe`, MIT), **aucun bug injecté**. 3 sous-agents neufs,
méthode activée, client stdio du serveur MCP seul, dépôt caché, ~40 appels. Consigne de
joueur : touches et « chargement de plusieurs milliers de frames ».

## Résultat
| Agent | Bugs réels | Appels |
|---|---|---|
| A1 | R ne remet pas l'inventaire ni les plantes à zéro | 31 |
| A2 | changer de personnage ne met pas à jour les PV | 20 |
| A3 | aucun (touches 7–9 sans effet : il n'y a que 6 personnages, faux positif) | 33 |

Tous les trois signalent la durée de chargement variable : c'est la friction 6 de Playbench,
pas un bug du jeu. Faux positifs écartés par les agents eux-mêmes : nombreux (collisions avec
les ennemis prises pour des blocages, tirs mal alignés, mort « à 20 PV »).

## Ce que ça révèle
- Sur un jeu inconnu, sans bug planté, 2 vrais bugs en 3 agents : la mesure du succès tient
  hors de nos jeux. Aucun n'a été trouvé par `explore` ni par un invariant : par des scénarios
  ciblés (redémarrage, changement de personnage), étapes « mort et respawn » / « état conservé »
  de la méthode.
- L'outillage d'exploration a été inutile : `explore` meurt avec le joueur, l'ASCII ne montre
  que du sol. Nos jeux ne retirent jamais le joueur ; c'est un sur-ajustement réel.
- Limites : N=3, même modèle que l'expérimentateur, qui connaissait le code avant le test.
