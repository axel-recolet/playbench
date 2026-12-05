//! Vue ASCII : projette des boîtes 2D (centre, taille) sur une grille de
//! caractères, ligne du haut = y le plus grand. Sans rendu ni fenêtre.

use bevy::prelude::*;

/// Boîte à dessiner avec un caractère.
pub struct Glyph {
    pub ch: char,
    pub center: Vec2,
    pub size: Vec2,
}

/// Fenêtre de la vue : centre, nombre de colonnes et de lignes, taille d'une case (px).
pub struct View {
    pub center: Vec2,
    pub cols: usize,
    pub rows: usize,
    pub cell: f32,
}

impl View {
    /// Coin bas-gauche de la vue, aligné sur la grille du monde (multiples de `cell`) :
    /// la case qui contient `center` est la case du milieu.
    fn origin(&self) -> Vec2 {
        let mid = (self.center / self.cell).floor();
        let half = Vec2::new((self.cols / 2) as f32, (self.rows / 2) as f32);
        (mid - half) * self.cell
    }

    /// Cases dont le centre est dans `[lo, hi[` sur un axe ; à défaut (boîte plus petite
    /// qu'une case), la case qui contient le milieu. Bornées à `n`.
    fn span(&self, lo: f32, hi: f32, n: usize) -> std::ops::Range<usize> {
        let (lo, hi) = (lo / self.cell, hi / self.cell);
        let (mut a, mut b) = ((lo - 0.5).ceil(), (hi - 0.5).ceil());
        if b <= a {
            a = ((lo + hi) / 2.0).floor();
            b = a + 1.0;
        }
        let clamp = |v: f32| v.clamp(0.0, n as f32) as usize;
        clamp(a)..clamp(b)
    }
}

/// Dessine les glyphes dans l'ordre : le dernier recouvre les précédents.
pub fn render(glyphs: &[Glyph], view: &View) -> String {
    let mut grid = vec![vec![' '; view.cols]; view.rows];
    let origin = view.origin();
    for g in glyphs {
        let lo = g.center - g.size / 2.0 - origin;
        let hi = g.center + g.size / 2.0 - origin;
        for row in view.span(lo.y, hi.y, view.rows) {
            for col in view.span(lo.x, hi.x, view.cols) {
                grid[view.rows - 1 - row][col] = g.ch;
            }
        }
    }
    grid.into_iter().map(String::from_iter).collect::<Vec<_>>().join("\n")
}
