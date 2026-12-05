//! Physique minimale : gravité, saut et collisions AABB, sans moteur physique.
//! Fonctions pures, indépendantes de Bevy ECS, donc testables directement.

use bevy::math::Vec2;

/// Durée d'un pas fixe (60 Hz).
pub const DT: f32 = 1.0 / 60.0;
pub const GRAVITY: f32 = -2400.0;
pub const RUN_SPEED: f32 = 200.0;
pub const JUMP_SPEED: f32 = 800.0;

/// Boîte alignée sur les axes, définie par son centre et sa taille.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub center: Vec2,
    pub size: Vec2,
}

impl Aabb {
    /// Vrai si les boîtes se chevauchent ou sont à moins de `margin` l'une de l'autre.
    pub fn touches(&self, other: &Aabb, margin: f32) -> bool {
        let gap = (self.center - other.center).abs() - (self.size + other.size) / 2.0;
        gap.x <= margin && gap.y <= margin
    }
}

/// Obstacle : une boîte, éventuellement traversable par le dessous.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub aabb: Aabb,
    /// Plateforme « one-way » : ne bloque qu'un corps qui tombe dessus.
    pub one_way: bool,
}

/// Résultat d'un déplacement : nouvelle position et index du solide sous les pieds.
#[derive(Debug, PartialEq)]
pub struct MoveResult {
    pub center: Vec2,
    pub ground: Option<usize>,
}

/// Nouvelle vitesse après un pas, selon la direction (-1, 0, 1) et le saut.
pub fn next_velocity(vel: Vec2, dir: f32, jump: bool, grounded: bool) -> Vec2 {
    let y = if jump && grounded {
        JUMP_SPEED
    } else {
        vel.y + GRAVITY * DT
    };
    Vec2::new(dir * RUN_SPEED, y)
}

/// Déplace `body` de `delta`, axe par axe, en l'arrêtant contre les `solids`.
pub fn move_and_collide(body: Aabb, delta: Vec2, solids: &[Solid]) -> MoveResult {
    let mut center = body.center;
    center.x = sweep_axis(center, body.size, delta.x, solids, 0).0;
    let (y, hit) = sweep_axis(center, body.size, delta.y, solids, 1);
    center.y = y;
    let ground = if delta.y < 0.0 { hit } else { None };
    MoveResult { center, ground }
}

/// Déplace le centre sur un axe (0 = x, 1 = y) et renvoie la coordonnée finale
/// ainsi que l'index du solide heurté.
fn sweep_axis(center: Vec2, size: Vec2, d: f32, solids: &[Solid], axis: usize) -> (f32, Option<usize>) {
    let mut moved = center;
    moved[axis] += d;
    let mut result = (moved[axis], None);
    for (i, solid) in solids.iter().enumerate() {
        let s = &solid.aabb;
        if !overlaps(moved, size, s) || ignores(solid, center, size, d, axis) {
            continue;
        }
        let half = (size[axis] + s.size[axis]) / 2.0;
        let stop = if d > 0.0 { s.center[axis] - half } else { s.center[axis] + half };
        let closer = if d > 0.0 { stop < result.0 } else { stop > result.0 };
        if result.1.is_none() || closer {
            result = (stop, Some(i));
        }
    }
    result
}

/// Une plateforme one-way n'arrête qu'un corps qui descend et était au-dessus.
fn ignores(solid: &Solid, center: Vec2, size: Vec2, d: f32, axis: usize) -> bool {
    if !solid.one_way {
        return false;
    }
    let top = solid.aabb.center.y + solid.aabb.size.y / 2.0;
    axis == 0 || d >= 0.0 || center.y - size.y / 2.0 < top
}

fn overlaps(center: Vec2, size: Vec2, s: &Aabb) -> bool {
    let gap = (center - s.center).abs() - (size + s.size) / 2.0;
    gap.x < 0.0 && gap.y < 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(x: f32, y: f32, w: f32, h: f32) -> Aabb {
        Aabb { center: Vec2::new(x, y), size: Vec2::new(w, h) }
    }

    #[test]
    fn deux_boites_accolees_se_touchent() {
        let a = boxed(0.0, 0.0, 10.0, 10.0);
        assert!(a.touches(&boxed(10.0, 0.0, 10.0, 10.0), 1.0));
        assert!(!a.touches(&boxed(12.0, 0.0, 10.0, 10.0), 1.0));
    }

    #[test]
    fn la_gravite_accelere_vers_le_bas_en_l_air() {
        let v = next_velocity(Vec2::ZERO, 0.0, false, false);
        assert_eq!(v, Vec2::new(0.0, GRAVITY * DT));
    }

    #[test]
    fn le_saut_ne_part_que_du_sol() {
        assert_eq!(next_velocity(Vec2::ZERO, 0.0, true, true).y, JUMP_SPEED);
        assert!(next_velocity(Vec2::ZERO, 0.0, true, false).y < 0.0);
    }

    #[test]
    fn la_direction_fixe_la_vitesse_horizontale() {
        assert_eq!(next_velocity(Vec2::ZERO, 1.0, false, true).x, RUN_SPEED);
        assert_eq!(next_velocity(Vec2::new(RUN_SPEED, 0.0), 0.0, false, true).x, 0.0);
    }

    #[test]
    fn le_corps_atterrit_sur_le_sol() {
        let ground = boxed(0.0, 0.0, 100.0, 10.0);
        let body = boxed(0.0, 16.0, 20.0, 20.0);
        let r = move_and_collide(body, Vec2::new(0.0, -10.0), &[solid(ground)]);
        assert_eq!(r.center, Vec2::new(0.0, 15.0));
        assert_eq!(r.ground, Some(0));
    }

    #[test]
    fn le_mur_bloque_le_deplacement_horizontal() {
        let wall = boxed(30.0, 0.0, 10.0, 100.0);
        let body = boxed(0.0, 0.0, 20.0, 20.0);
        let r = move_and_collide(body, Vec2::new(30.0, 0.0), &[solid(wall)]);
        assert_eq!(r.center.x, 15.0);
        assert_eq!(r.ground, None);
    }

    fn solid(a: Aabb) -> Solid {
        Solid { aabb: a, one_way: false }
    }

    #[test]
    fn plateforme_one_way_traversable_par_le_dessous() {
        let p = Solid { aabb: boxed(0.0, 30.0, 100.0, 10.0), one_way: true };
        let body = boxed(0.0, 0.0, 20.0, 20.0);
        let r = move_and_collide(body, Vec2::new(0.0, 30.0), &[p]);
        assert_eq!(r.center.y, 30.0);
    }

    #[test]
    fn plateforme_one_way_porte_un_corps_qui_tombe() {
        let p = Solid { aabb: boxed(0.0, 0.0, 100.0, 10.0), one_way: true };
        let body = boxed(0.0, 16.0, 20.0, 20.0);
        let r = move_and_collide(body, Vec2::new(0.0, -10.0), &[p]);
        assert_eq!(r, MoveResult { center: Vec2::new(0.0, 15.0), ground: Some(0) });
    }

    #[test]
    fn deplacement_libre_sans_obstacle() {
        let body = boxed(0.0, 50.0, 20.0, 20.0);
        let r = move_and_collide(body, Vec2::new(3.0, -2.0), &[]);
        assert_eq!(r, MoveResult { center: Vec2::new(3.0, 48.0), ground: None });
    }
}
