// Bug trouvé par l'exploration : la raquette, en se déplaçant, heurte la balle par le
// côté ; la balle n'est réfléchie qu'en x, continue de descendre et passe sous la
// raquette (avec les vies, elle est perdue). Ce scénario ÉCHOUE tant que le bug existe.
// Joueur : un bot qui suit la balle avec un décalage pseudo-aléatoire (graine 3) ;
// l'aléatoire seul perd ses 3 vies trop vite pour atteindre le bug.
invariant("balle pas enfoncée dans la raquette", || entities_with("Ball").all(|b| (b.pos().x - player().pos().x).abs() >= 68.0 || (b.pos().y - player().pos().y).abs() >= 18.0));
let seed = 3 * 7919;
let offset = 0.0;
for i in 0..1200 {
  if entities_with("Ball").len() == 0 { break; }
  if i % 20 == 0 { seed = (seed * 1103515245 + 12345) % 2147483648; offset = (seed % 160 - 80).to_float(); }
  let target = entities_with("Ball")[0].pos().x + offset;
  let x = player().pos().x;
  if target < x - 8.0 { press("ArrowLeft", 3); } else if target > x + 8.0 { press("ArrowRight", 3); } else { step(3); }
}
