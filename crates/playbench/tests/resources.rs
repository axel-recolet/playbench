//! Ressources observées (`observe_resource`) lues par `resource(nom)`, et pas fixe
//! du jeu respecté en pas-à-pas.

use bevy::prelude::*;
use playbench::prelude::*;

#[derive(Resource, Observable)]
struct Score(usize);

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PlaybenchPlugin::stepped()))
        .observe_resource::<Score>()
        .insert_resource(Score(7));
    app
}

#[test]
fn ressource_lisible_depuis_rhai() {
    let r = run_script(app(), "res", r#"assert(resource("Score") == 7, "score");"#);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn ressource_non_observee_est_une_erreur() {
    let r = run_script(app(), "res", r#"resource("Lives");"#);
    assert!(!r.passed);
    assert!(r.summary().contains("ressource non observée : Lives"), "{}", r.summary());
}

#[test]
fn un_tick_par_frame_au_pas_du_jeu() {
    let mut app = app();
    app.insert_resource(Time::<Fixed>::from_hz(64.0));
    app.finish();
    app.update();
    for _ in 0..64 { app.update(); }
    let fixed = app.world().resource::<Time<Fixed>>();
    assert_eq!(fixed.elapsed().as_micros(), 1_000_000);
    assert_eq!(fixed.overstep().as_nanos(), 0);
}
