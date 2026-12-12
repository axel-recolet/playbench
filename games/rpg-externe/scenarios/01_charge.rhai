// Chargement asynchrone (carte générée en tâche de fond) : le nombre de frames
// dépend de l'horloge réelle, on attend donc l'apparition du joueur.
wait_until(|| entities_with("Health").len() > 0, 100000);
assert(entities_with("Enemy").len() == 2, "deux ennemis au départ");
assert(player().get("Health").current == 100.0, "joueur à 100 PV");
assert(resource("Inventory") == "empty", "inventaire vide");
let x = player().pos().x;
hold(["ArrowLeft"], 30);
assert(player().pos().x < x, "les flèches déplacent le joueur");
