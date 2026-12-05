//! Vue ASCII : projection de boîtes 2D sur une grille de caractères.

use bevy::prelude::*;
use playbench::ascii::{Glyph, View, render};

fn glyph(ch: char, x: f32, y: f32, w: f32, h: f32) -> Glyph {
    Glyph { ch, center: Vec2::new(x, y), size: Vec2::new(w, h) }
}

#[test]
fn le_sol_et_le_joueur_se_dessinent_sur_la_grille() {
    // 8 x 4 cases de 16 px centrées en (0, 16) : x de -64 à 64, y de -16 à 48.
    let view = View { center: Vec2::new(0.0, 16.0), cols: 8, rows: 4, cell: 16.0 };
    let glyphs = [glyph('#', 0.0, -10.0, 200.0, 20.0), glyph('@', 8.0, 16.0, 16.0, 32.0)];
    let lines: Vec<String> = render(&glyphs, &view).lines().map(String::from).collect();
    assert_eq!(lines, ["........", "....@...", "....@...", "########"].map(|l| l.replace('.', " ")));
}

#[test]
fn le_dernier_glyphe_l_emporte_et_le_hors_champ_est_ignore() {
    let view = View { center: Vec2::ZERO, cols: 4, rows: 1, cell: 16.0 };
    let glyphs = [glyph('#', 0.0, 8.0, 64.0, 16.0), glyph('k', -24.0, 8.0, 8.0, 8.0), glyph('z', 500.0, 8.0, 16.0, 16.0)];
    assert_eq!(render(&glyphs, &view), "k###");
}

/// Faux jeu : un sol sans nom, une clé nommée, le joueur.
fn sprite_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, playbench::PlaybenchPlugin::stepped()));
    app.insert_resource(playbench::world::PlayerSpawner(|w, at| {
        let body = Sprite::from_color(Color::WHITE, Vec2::new(16.0, 32.0));
        w.spawn((playbench::world::Player, body, Transform::from_translation(at.extend(0.0))));
    }));
    app.add_systems(Startup, |mut c: Commands| {
        c.spawn((Name::new("start"), playbench::world::SpawnPoint, Transform::from_xyz(8.0, 16.0, 0.0)));
        c.spawn((Sprite::from_color(Color::WHITE, Vec2::new(200.0, 20.0)), Transform::from_xyz(0.0, -10.0, 0.0)));
        let key = Sprite::from_color(Color::WHITE, Vec2::splat(12.0));
        c.spawn((Name::new("room2/key_red"), key, Transform::from_xyz(-40.0, 8.0, 0.0)));
    });
    app
}

#[test]
fn ascii_rhai_dessine_autour_du_joueur_avec_legende() {
    let code = r#"spawn_player("start"); let v = ascii(8, 4);
        assert(v == "        \n    @   \n k  @   \n########\nk=room2/key_red", v);"#;
    let r = playbench::run_script(sprite_app(), "ascii", code);
    assert!(r.passed, "{}", r.summary());
    assert_eq!(r.events.last().unwrap().kind, "ascii");
}

#[test]
fn une_boite_non_alignee_garde_sa_taille() {
    // 32 px à cheval sur 3 cases : seules les cases dont le centre est couvert comptent.
    let view = View { center: Vec2::ZERO, cols: 6, rows: 1, cell: 16.0 };
    assert_eq!(render(&[glyph('@', 4.0, 0.0, 32.0, 8.0)], &view), "  @@  ");
}

#[test]
fn la_legende_liste_tous_les_noms_d_une_lettre() {
    let code = r#"spawn_player("start"); let v = ascii(8, 4);
        assert(v.ends_with("k=key_blue,room2/key_red"), v);"#;
    let mut app = sprite_app();
    app.add_systems(Startup, |mut c: Commands| {
        let key = Sprite::from_color(Color::WHITE, Vec2::splat(12.0));
        c.spawn((Name::new("key_blue"), key, Transform::from_xyz(56.0, 8.0, 0.0)));
    });
    let r = playbench::run_script(app, "legende", code);
    assert!(r.passed, "{}", r.summary());
}

#[test]
fn des_bords_sur_les_centres_de_cases_ne_comptent_qu_une_fois() {
    // 32 px de x = 8 à 40 : les centres de cases 8, 24 et 40 ; seuls 8 et 24 comptent.
    let view = View { center: Vec2::ZERO, cols: 6, rows: 1, cell: 16.0 };
    assert_eq!(render(&[glyph('e', 24.0, 0.0, 32.0, 8.0)], &view), "   ee ");
}

#[test]
fn un_echec_ajoute_une_vue_ascii_au_resume() {
    let r = playbench::run_script(sprite_app(), "echec", r#"spawn_player("start"); assert(false, "raté"); assert(false, "encore");"#);
    let views: Vec<_> = r.events.iter().filter(|e| e.kind == "fail_view").collect();
    assert_eq!(views.len(), 1, "une seule vue, au premier échec");
    let summary = r.summary();
    assert!(summary.contains("vue à la frame 0") && summary.contains('@'), "{summary}");
    assert_eq!(summary.matches('@').count(), views[0].detail.matches('@').count(), "vue non dupliquée : {summary}");
}

#[test]
fn une_erreur_de_script_ajoute_aussi_la_vue() {
    let r = playbench::run_script(sprite_app(), "erreur", r#"spawn_player("start"); fonction_inconnue();"#);
    assert!(r.events.iter().any(|e| e.kind == "fail_view"), "{}", r.summary());
}
