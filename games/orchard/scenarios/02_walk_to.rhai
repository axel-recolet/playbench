// walk_to en vue de dessus : le joueur va droit à chaque fruit, en diagonale si besoin.
spawn_player("start");
walk_to("pear");
assert(player().has("pear"), "poire cueillie en diagonale");
walk_to("plum");
assert(player().has("plum"), "prune cueillie");
walk_to("apple");
assert(player().has("apple"), "pomme cueillie");
assert(events("pick") == ["pear", "plum", "apple"], "ordre de cueillette");
