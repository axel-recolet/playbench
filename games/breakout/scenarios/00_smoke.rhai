// La raquette suit les flèches du clavier.
let x0 = player().pos().x;
press("ArrowLeft", 30);
assert(player().pos().x < x0, "la raquette va à gauche");
