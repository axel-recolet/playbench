// Salle 5 : les pics tuent, le joueur réapparaît au dernier checkpoint touché.
spawn_player("room5/start");
walk_to("spikes");
assert(last_event("death") == "spikes", "tué par les pics");
assert(last_event("respawn") == "room5/start", "réapparu au départ");
assert(player().get("Health").hp == 3, "PV restaurés");
// Sauter par-dessus les pics, puis activer le checkpoint.
press("right", 24);
press("jump", 1);
press("right", 45);
walk_to("checkpoint_mid");
assert(last_event("checkpoint") == "checkpoint_mid", "checkpoint activé");
walk_to("spikes_2");
assert(events("death").len() == 2, "deux morts");
assert(last_event("respawn") == "checkpoint_mid", "réapparu au checkpoint");
