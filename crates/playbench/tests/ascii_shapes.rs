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

#[test]
fn un_sprite_d_atlas_prend_la_taille_de_sa_case_pas_de_toute_l_image() {
    // RPG externe : planche de 8 × 1 cases de 16 px ; avant, le joueur couvrait la vue.
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), PlaybenchPlugin::stepped()));
    app.init_asset::<Image>().init_asset::<TextureAtlasLayout>();
    app.add_systems(Startup, |mut c: Commands, mut images: ResMut<Assets<Image>>, mut layouts: ResMut<Assets<TextureAtlasLayout>>| {
        let size = Extent3d { width: 128, height: 16, depth_or_array_layers: 1 };
        let image = images.add(Image::new_fill(size, TextureDimension::D2, &[255; 4], TextureFormat::Rgba8Unorm, RenderAssetUsages::default()));
        let layout = layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(16), 8, 1, None, None));
        c.spawn((Player, Sprite::from_atlas_image(image, TextureAtlas { layout, index: 2 }), Transform::default()));
    });
    let r = run_script(app, "t.rhai", r#"print(ascii(12, 3));"#);
    let v = &r.events.iter().find(|e| e.kind == "ascii").expect("vue").detail;
    assert_eq!(v.matches('@').count(), 1, "une case de 16 px :\n{v}");
}

#[test]
fn une_grande_entite_sans_nom_mais_observee_garde_sa_lettre() {
    // RPG externe : ennemis de 96 px sans nom, perdus dans les `#` du sol.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), PlaybenchPlugin::stepped()));
    app.observe::<Puck>();
    app.add_systems(Startup, |mut c: Commands| {
        let sized = |x: f32, s: f32| (Sprite::from_color(Color::WHITE, Vec2::splat(s)), Transform::from_xyz(x, 0.0, 0.0));
        c.spawn(sized(0.0, 400.0)); // sol
        c.spawn((Player, sized(0.0, 16.0)));
        c.spawn((Puck, sized(64.0, 48.0)));
    });
    let r = run_script(app, "t.rhai", r#"print(ascii(16, 5));"#);
    let v = &r.events.iter().find(|e| e.kind == "ascii").expect("vue").detail;
    assert!(v.contains("ppp") && v.contains("p=Puck"), "{v}");
}
