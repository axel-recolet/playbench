// Chaque brique cassée ajoute 1 au score (ressource `Score`).
// La raquette suit la balle jusqu'à la première brique.
let bricks = entities_with("Brick").len();
assert(resource("Score") == 0, "score nul au départ");
for i in 0..1000 {
  if resource("Score") > 0 || entities_with("Ball").len() == 0 { break; }
  let dx = entities_with("Ball")[0].pos().x - player().pos().x;
  if dx < -8.0 { press("ArrowLeft", 2); } else if dx > 8.0 { press("ArrowRight", 2); } else { step(2); }
}
assert(resource("Score") > 0, "une brique cassée");
assert(resource("Score") == bricks - entities_with("Brick").len(), "score = briques cassées");
