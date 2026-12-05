// Exploration à graine fixe depuis la salle 1 : ni chute dans le vide, ni caisse hors
// de la salle 3, ni blocage, ni morts en boucle.
spawn_player("room1/start");
invariant("au-dessus du vide", || player().pos().y > -250.0);
invariant("caisses dans la salle 3", || entities_with("Crate").all(|c| c.pos().x < 2800.0));
let res = explore(#{ seed: 1, frames: 1800, actions: #{ right: 3, jump: 2, left: 1, interact: 1 } });
assert(!res.found, "l'exploration ne trouve aucun problème");
