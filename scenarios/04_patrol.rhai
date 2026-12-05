// Salle 4 : sauter au bon moment par-dessus l'ennemi en patrouille.
spawn_player("room4/start");
wait_until(|| entity("enemy").pos().x - player().pos().x < 40.0, 300);
press("jump", 1);
step(40);
assert(entity("enemy").pos().x < player().pos().x, "l'ennemi est passé sous le joueur");
assert(player().get("Health").hp == 3, "aucun dégât");
