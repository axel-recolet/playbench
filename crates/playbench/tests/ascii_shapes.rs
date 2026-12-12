//! Vue ASCII d'un jeu comme Breakout : sprites de couleur dimensionnés par
//! `Transform::scale` (sans `custom_size`) et balle en `Mesh2d`.

use bevy::prelude::*;
use playbench::prelude::*;

/// Composant observé d'une entité sans nom (comme la balle de Breakout).
#[derive(Component, Observable)]
struct Puck;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), PlaybenchPlugin::stepped()));
    app.init_asset::<Mesh>();
    app.observe::<Puck>();
    app.add_systems(Startup, |mut c: Commands, mut meshes: ResMut<Assets<Mesh>>| {
        let scaled = |x: f32, y: f32, w: f32, h: f32| Transform::from_xyz(x, y, 0.0).with_scale(Vec3::new(w, h, 1.0));
        c.spawn((Player, Sprite::from_color(Color::WHITE, Vec2::ONE), scaled(0.0, 0.0, 64.0, 16.0)));
        c.spawn((Sprite { color: Color::WHITE, ..default() }, scaled(0.0, -24.0, 128.0, 16.0)));
        let ball = meshes.add(Circle::new(0.5));
        c.spawn((Name::new("ball"), Mesh2d(ball.clone()), scaled(40.0, 24.0, 16.0, 16.0)));
        c.spawn((Puck, Mesh2d(ball), scaled(-40.0, 24.0, 16.0, 16.0)));
    });
    app
}

fn view() -> String {
    let r = run_script(app(), "t.rhai", r#"print(ascii(8, 4));"#);
    assert!(r.passed, "{}", r.summary());
    r.events.iter().find(|e| e.kind == "ascii").expect("vue").detail.clone()
}

#[test]
fn les_sprites_sans_custom_size_prennent_la_taille_de_leur_echelle() {
    let v = view();
    assert!(v.contains("@@@@"), "raquette 64 px = 4 cases :\n{v}");
    assert!(v.contains("########"), "mur 128 px = 8 cases :\n{v}");
}

#[test]
fn les_meshes_2d_sont_dessines() {
    let v = view();
    assert!(v.contains('b') && v.contains("b=ball"), "balle en Mesh2d :\n{v}");
}

#[test]
fn une_petite_entite_sans_nom_prend_l_initiale_de_son_composant_observe() {
    let v = view();
    assert!(v.contains('p') && v.contains("p=Puck"), "Puck sans nom :
{v}");
}
