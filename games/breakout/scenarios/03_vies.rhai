// 3 vies : la balle qui passe sous la raquette est perdue et repart du centre ;
// après 3 pertes, la partie est finie (plus de balle).
assert(player().get("Lives") == 3, "3 vies au départ");
press("ArrowLeft", 60); // la raquette s'écarte, la balle part en bas à droite
wait_until(|| player().get("Lives") == 2, 300);
let b = entities_with("Ball")[0].pos();
assert(b.x.abs() < 10.0 && b.y > -60.0, "la balle repart du centre");
wait_until(|| player().get("Lives") == 0, 600);
step(5);
assert(entities_with("Ball").len() == 0, "partie finie : plus de balle");
