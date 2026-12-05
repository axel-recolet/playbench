// Salle 1 : le saut atteint-il la plateforme B ?
spawn_player("room1/start");
press("right", 60);
press("jump", 1);
step(30);
assert(player().on_platform("B"), "le joueur doit atterrir sur B");
