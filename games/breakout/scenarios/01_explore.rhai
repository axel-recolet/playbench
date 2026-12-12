// Exploration à graine fixe : la balle reste entre les murs (le bas est ouvert) et garde sa vitesse.
// (L'invariant « balle pas enfoncée dans la raquette » trouve un bug : voir 02.)
let v0 = entities_with("Ball")[0].get("Velocity");
let speed0 = (v0.x * v0.x + v0.y * v0.y).sqrt();
invariant("balle entre les murs", || entities_with("Ball").all(|b| b.pos().x.abs() < 450.0 && b.pos().y < 300.0));
invariant("vitesse constante", || entities_with("Ball").all(|b| { let v = b.get("Velocity"); ((v.x * v.x + v.y * v.y).sqrt() - speed0).abs() < 0.01 }));
// stall: 0 : la raquette ne fait que des allers-retours, il n'y a pas de zone à découvrir.
let res = explore(#{ seed: 1, frames: 3600, actions: #{ ArrowLeft: 1, ArrowRight: 1 }, stall: 0 });
assert(!res.found, "l'exploration ne trouve aucun problème");
