// Bug trouvé par l'exploration (graine 6) : la raquette, en se déplaçant, heurte la
// balle par le côté ; la balle n'est réfléchie qu'en x, continue de descendre et
// reste coincée sous la raquette. Ce scénario ÉCHOUE tant que le bug existe.
invariant("balle pas enfoncée dans la raquette", || entities_with("Ball").all(|b|
  (b.pos().x - player().pos().x).abs() >= 68.0 || (b.pos().y - player().pos().y).abs() >= 18.0));
// explore graine 6, à placer après le setup
hold(["ArrowRight"], 107);
hold(["ArrowLeft"], 64);
hold(["ArrowRight", "ArrowLeft"], 105);
hold(["ArrowLeft"], 16);
