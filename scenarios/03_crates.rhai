// Salle 3 : une caisse se pousse d'une case ; contre le mur, elle bloque.
spawn_player("room3/start");
assert(entity("crate_a").cell().x == 6, "crate_a en case 6 au départ");
walk_to("crate_a");
press("right", 8);
assert(entity("crate_a").cell().x == 7, "crate_a poussée d'une case");
walk_to("crate_b");
press("left", 30);
assert(entity("crate_b").cell().x == 1, "crate_b bloquée par le mur");
assert(player().pos().x > entity("crate_b").pos().x, "le joueur ne traverse pas la caisse");
