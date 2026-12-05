// Salle 6 : enchaîner salle 5 → salle 6, lire le HUD, actionner le levier.
spawn_player("room5/start");
press("right", 24);
press("jump", 1);
press("right", 45);
walk_to("checkpoint_mid");
press("right", 24);
press("jump", 1);
press("right", 45);
walk_to("lever");
assert(player().get("InRoom") == "room6", "entré en salle 6");
assert(last_event("room_enter") == "room6", "transition signalée");
assert(ui_text("hud/room") == "room6", "HUD : salle");
assert(ui_text("hud/hp") == "PV 3", "HUD : PV");
press("interact", 1);
assert(last_event("victory") == "lever", "levier actionné");
assert(ui_text("hud/message") == "Gagné !", "HUD : message de victoire");
assert(events("death").len() == 0, "aucune mort");
