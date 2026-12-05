// Cueillette : le joueur monte jusqu'à la pomme, la ramasse, le score suit.
spawn_player("start");
hold(["up"], 30);
assert(player().pos().y == 60.0, "2 px par frame vers le haut");
hold(["up"], 12);  // y = 84 : à 16 px de la pomme
assert(player().has("apple"), "pomme cueillie");
assert(last_event("pick") == "apple", "événement pick");
step(1);
assert(ui_text("hud/score") == "Fruits 1", "HUD à jour");
assert(!snapshot().contains("apple pos"), "pomme retirée du verger");
