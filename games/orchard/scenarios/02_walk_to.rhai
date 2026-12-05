// walk_to en vue de dessus : le joueur va droit à chaque fruit, en diagonale si besoin.
spawn_player("start");
walk_to("pear");
assert(player().get("Inventory").contains("pear"), "poire cueillie en diagonale");
walk_to("plum");
assert(player().get("Inventory").contains("plum"), "prune cueillie");
walk_to("apple");
assert(player().get("Inventory").contains("apple"), "pomme cueillie");
assert(events("pick") == ["pear", "plum", "apple"], "ordre de cueillette");
