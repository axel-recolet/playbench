// Salle 5 : un checkpoint franchi en sautant par-dessus doit quand même s'activer
// (bug trouvé au playtest à l'aveugle n°3 : la colonne de 64 px se sautait).
spawn_player("room5/start");
press("right", 24);
press("jump", 1);
press("right", 45);
// S'arrêter avant le checkpoint, puis le franchir en l'air.
press("right", 8);
print(`x avant le saut : ${player().pos().x}`);
press("jump", 1);
press("right", 20);
print(`y au passage : ${player().pos().y}`);
press("right", 15);
assert(player().pos().x > 4080.0, "checkpoint franchi");
assert(last_event("checkpoint") == "checkpoint_mid", "checkpoint activé en sautant");
