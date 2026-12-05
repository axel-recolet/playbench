//! Logique pure de l'exploration à graine fixe : RNG déterministe, tirage des
//! segments d'entrées, détection de blocage et script de replay.

use bevy::math::Vec2;

/// Générateur xorshift64* : déterministe, sans dépendance.
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Self((seed ^ 0x9E37_79B9_7F4A_7C15).max(1))
    }

    pub(crate) fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Entier uniforme dans `0..n` (n > 0).
    pub(crate) fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Segment d'entrées : actions maintenues pendant `frames` frames.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Segment {
    pub actions: Vec<String>,
    pub frames: u64,
}

/// Tire un segment : une action selon les poids, parfois une seconde (ex. courir
/// et sauter), pendant 1 à `max` frames.
pub(crate) fn pick(rng: &mut Rng, weights: &[(String, u64)], max: u64) -> Segment {
    let mut actions = vec![weighted(rng, weights)];
    if weights.len() > 1 && rng.below(2) == 0 {
        let second = weighted(rng, weights);
        if !actions.contains(&second) {
            actions.push(second);
        }
    }
    Segment { actions, frames: 1 + rng.below(max.max(1)) }
}

fn weighted(rng: &mut Rng, weights: &[(String, u64)]) -> String {
    let total: u64 = weights.iter().map(|(_, w)| w).sum();
    let mut r = rng.below(total.max(1));
    for (name, w) in weights {
        if r < *w {
            return name.clone();
        }
        r -= w;
    }
    weights[0].0.clone()
}

/// Côté d'une case de la grille de progrès (unités du monde).
pub(crate) const PROGRESS_CELL: f32 = 32.0;

/// Détecte l'absence de progrès : aucune nouvelle case de la grille visitée
/// pendant `limit` frames (joueur immobile, ou qui tourne en rond).
pub(crate) struct Progress {
    seen: std::collections::HashSet<(i32, i32)>,
    last_new: u64,
    limit: u64,
}

impl Progress {
    pub(crate) fn new(pos: Vec2, frame: u64, limit: u64) -> Self {
        let mut p = Self { seen: Default::default(), last_new: frame, limit };
        p.seen.insert(cell(pos));
        p
    }

    /// Met à jour avec la position à `frame` ; vrai si le joueur ne progresse plus.
    pub(crate) fn update(&mut self, pos: Vec2, frame: u64) -> bool {
        if self.seen.insert(cell(pos)) {
            self.last_new = frame;
        }
        self.limit > 0 && frame - self.last_new >= self.limit
    }

    /// Une mort n'est pas un blocage (obstacle mortel, pas mur) : le compteur repart.
    pub(crate) fn died(&mut self, frame: u64) {
        self.last_new = frame;
    }
}

fn cell(pos: Vec2) -> (i32, i32) {
    ((pos.x / PROGRESS_CELL).floor() as i32, (pos.y / PROGRESS_CELL).floor() as i32)
}

/// Écart maximal entre deux morts d'une même boucle (frames).
pub(crate) const DEATH_LOOP_GAP: u64 = 15;

/// Détecte les morts en boucle : `limit` morts séparées de moins de `DEATH_LOOP_GAP` frames.
pub(crate) struct DeathLoop {
    last: Option<u64>,
    streak: u64,
    limit: u64,
}

impl DeathLoop {
    pub(crate) fn new(limit: u64) -> Self {
        Self { last: None, streak: 0, limit }
    }

    /// Enregistre une mort à `frame` ; vrai si la boucle atteint la limite.
    pub(crate) fn death(&mut self, frame: u64) -> bool {
        let close = self.last.is_some_and(|l| frame - l < DEATH_LOOP_GAP);
        self.streak = if close { self.streak + 1 } else { 1 };
        self.last = Some(frame);
        self.limit > 0 && self.streak >= self.limit
    }
}

/// Script Rhai qui rejoue les segments (à placer après le setup du scénario).
pub(crate) fn replay_script(segments: &[Segment]) -> String {
    let lines: Vec<String> = segments
        .iter()
        .filter(|s| s.frames > 0)
        .map(|s| {
            let actions: Vec<String> = s.actions.iter().map(|a| format!("{a:?}")).collect();
            format!("hold([{}], {});", actions.join(", "), s.frames)
        })
        .collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meme_graine_meme_suite() {
        let (mut a, mut b) = (Rng::new(4), Rng::new(4));
        assert!((0..10).all(|_| a.next() == b.next()));
    }

    #[test]
    fn un_poids_nul_n_est_jamais_tire() {
        let w = vec![("left".into(), 0), ("right".into(), 1)];
        let mut rng = Rng::new(1);
        assert!((0..100).all(|_| pick(&mut rng, &w, 30).actions == ["right"]));
    }

    #[test]
    fn sans_nouvelle_case_pendant_la_limite_pas_de_progres() {
        let mut p = Progress::new(Vec2::ZERO, 0, 100);
        assert!(!p.update(Vec2::new(40.0, 0.0), 10), "nouvelle case à la frame 10");
        assert!(!p.update(Vec2::ZERO, 109), "retour sur une case connue");
        assert!(p.update(Vec2::new(40.0, 0.0), 110));
    }

    #[test]
    fn une_mort_n_est_pas_un_blocage() {
        let mut p = Progress::new(Vec2::ZERO, 0, 100);
        p.died(90);
        assert!(!p.update(Vec2::ZERO, 150), "obstacle mortel, pas mur : le compteur repart de la mort");
        assert!(p.update(Vec2::ZERO, 190));
    }

    #[test]
    fn seules_les_morts_rapprochees_forment_une_boucle() {
        let mut d = DeathLoop::new(3);
        assert!(!d.death(100) && !d.death(300) && !d.death(500), "morts espacées");
        assert!(!d.death(510) && d.death(520), "3 morts à moins de 15 frames d'écart");
        assert!(!d.death(540), "20 frames : plus une boucle");
    }

    #[test]
    fn replay_lisible() {
        let segs = vec![Segment { actions: vec!["right".into(), "jump".into()], frames: 3 }];
        assert_eq!(replay_script(&segs), r#"hold(["right", "jump"], 3);"#);
    }
}
