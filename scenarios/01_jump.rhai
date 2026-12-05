// Salle 1 : le saut atteint-il la plateforme B ?
spawn_player("room1/start");
press("right", 60);
press("jump", 1);
step(30);
assert(player().get("StandingOn") == "B", "le joueur doit atterrir sur B");
