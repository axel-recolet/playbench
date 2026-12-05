// Salle 2 : la clé rouge ouvre la porte nord.
spawn_player("room2/start");
assert(entity("door_north").get("Door").locked, "porte verrouillée au départ");
walk_to("key_red");
assert(player().get("Inventory").contains("key_red"), "clé ramassée");
walk_to("door_north");
assert(!entity("door_north").get("Door").locked, "porte ouverte avec la clé");
