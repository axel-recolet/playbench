// Fin du niveau : depuis l'entrée de la salle 6, l'exploration doit s'arrêter sur
// le but (levier actionné) au lieu de signaler un « blocage » contre le mur final.
spawn_player("room5/start");
press("right", 24);
press("jump", 1);
press("right", 45);
walk_to("checkpoint_mid");
press("right", 24);
press("jump", 1);
press("right", 45);
let res = explore(#{ seed: 2, frames: 3600, actions: #{ right: 2, left: 1, jump: 1, interact: 2 },
    goal: || last_event("victory") == "lever" });
assert(res.reached, "fin du niveau atteinte");
assert(!res.found, "aucun problème avant la fin");
