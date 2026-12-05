//! Rapport de scénario, pensé pour être lu par un agent (court !).

use bevy::prelude::*;
use serde::Serialize;

#[derive(Resource, Default, Debug, Serialize)]
pub struct Report {
    pub scenario: String,
    pub passed: bool,
    pub frames: u64,
    pub assertions: Vec<Assertion>,
    pub events: Vec<LogEntry>,
    /// Événements les plus anciens retirés du journal (plafond `MAX_EVENTS`).
    #[serde(skip_serializing_if = "is_zero")]
    pub events_dropped: u64,
}

/// Nombre maximal d'événements gardés : le rapport reste court.
pub const MAX_EVENTS: usize = 100;

fn is_zero(n: &u64) -> bool {
    *n == 0
}

fn is_one(n: &u32) -> bool {
    *n == 1
}

#[derive(Debug, Serialize)]
pub struct Assertion {
    pub frame: u64,
    pub expr: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LogEntry {
    pub frame: u64,
    pub kind: String,
    pub detail: String,
    /// Répétitions consécutives regroupées (omis si 1).
    #[serde(skip_serializing_if = "is_one")]
    pub count: u32,
    /// Frame de la dernière répétition (omis si aucune).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_frame: Option<u64>,
}

impl Report {
    /// Enregistre une assertion ; le rapport échoue dès qu'une assertion échoue.
    pub fn record(&mut self, expr: &str, ok: bool) {
        self.passed &= ok;
        let frame = self.frames;
        self.assertions.push(Assertion { frame, expr: expr.into(), ok, detail: None });
    }

    /// Enregistre la violation d'un invariant (assertion ratée, avec détail éventuel).
    pub fn violation(&mut self, expr: &str, detail: Option<String>) {
        self.record(expr, false);
        if let Some(last) = self.assertions.last_mut() {
            last.detail = detail;
        }
    }

    /// Enregistre une erreur fatale du script (ex. erreur Rhai).
    pub fn fail(&mut self, detail: &str) {
        self.passed = false;
        self.event("script_error", detail);
    }

    /// Ajoute un événement au journal : une répétition du précédent est regroupée,
    /// et au-delà de `MAX_EVENTS` les plus anciens sont retirés.
    pub fn event(&mut self, kind: &str, detail: &str) {
        let frame = self.frames;
        if let Some(last) = self.events.last_mut().filter(|e| e.kind == kind && e.detail == detail) {
            last.count += 1;
            last.last_frame = Some(frame);
            return;
        }
        let (kind, detail) = (kind.into(), detail.into());
        self.events.push(LogEntry { frame, kind, detail, count: 1, last_frame: None });
        if self.events.len() > MAX_EVENTS {
            self.events.remove(0);
            self.events_dropped += 1;
        }
    }

    /// Les `n` derniers événements du jeu (hors snapshots et erreurs), une ligne chacun.
    fn last_game_events(&self, n: usize) -> String {
        let game: Vec<&LogEntry> =
            self.events.iter().filter(|e| !matches!(e.kind.as_str(), "snapshot" | "script_error" | "ascii" | "fail_view")).collect();
        let tail = &game[game.len().saturating_sub(n)..];
        tail.iter().map(|e| format!("
  frame {} : {} {}", e.frame, e.kind, e.detail)).collect()
    }

    /// Écrit le rapport JSON (crée le dossier si besoin).
    pub fn write(&self, path: &str) -> std::io::Result<()> {
        let path = std::path::Path::new(path);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string(self)?)
    }

    /// Résumé court pour stdout (quelques lignes, lisible par un agent).
    pub fn summary(&self) -> String {
        let status = if self.passed { "PASS" } else { "FAIL" };
        let ok = self.assertions.iter().filter(|a| a.ok).count();
        let mut out = format!(
            "{status} {} ({} frames, {ok}/{} assertions)",
            self.scenario,
            self.frames,
            self.assertions.len()
        );
        for a in self.assertions.iter().filter(|a| !a.ok) {
            out += &format!("
  frame {} : {}", a.frame, a.expr);
        }
        if !self.passed {
            out += &self.last_game_events(5);
        }
        for e in self.events.iter().filter(|e| e.kind == "script_error") {
            out += &format!("
  frame {} : {} {}", e.frame, e.kind, e.detail);
        }
        if let Some(v) = self.events.iter().find(|e| e.kind == "fail_view") {
            out += &format!("
  vue à la frame {} :
{}", v.frame, indent(&v.detail));
        }
        out
    }
}

/// Indente chaque ligne de 4 espaces (vue ASCII dans le résumé).
fn indent(text: &str) -> String {
    text.lines().map(|l| format!("    {l}")).collect::<Vec<_>>().join("
")
}

/// Chemin du rapport : `$PLAYBENCH_REPORT` s'il est défini (passé en argument
/// pour rester testable), sinon `target/playbench/report.json`.
pub fn report_path(env: Option<String>) -> String {
    env.unwrap_or_else(|| "target/playbench/report.json".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> Report {
        Report { scenario: "s.rhai".into(), passed: true, frames: 90, ..default() }
    }

    #[test]
    fn une_assertion_ratee_fait_echouer_le_rapport() {
        let mut r = report();
        r.record("a", true);
        r.record("b", false);
        assert!(!r.passed);
        assert_eq!(r.assertions[1].frame, 90);
    }

    #[test]
    fn une_erreur_de_script_fait_echouer_et_laisse_un_evenement() {
        let mut r = report();
        r.fail("boom");
        assert!(!r.passed);
        assert_eq!(r.events[0].kind, "script_error");
    }

    #[test]
    fn le_resume_liste_les_echecs_seulement() {
        let mut r = report();
        r.record("ok", true);
        r.record("rate", false);
        assert_eq!(r.summary(), "FAIL s.rhai (90 frames, 1/2 assertions)\n  frame 90 : rate");
    }

    #[test]
    fn le_resume_d_un_succes_tient_en_une_ligne() {
        let mut r = report();
        r.record("ok", true);
        assert_eq!(r.summary(), "PASS s.rhai (90 frames, 1/1 assertions)");
    }

    #[test]
    fn evenements_identiques_consecutifs_regroupes() {
        let mut r = report();
        for f in 10..13 {
            r.frames = f;
            r.event("hit", "spikes");
        }
        r.event("death", "");
        r.event("hit", "spikes");
        assert_eq!(r.events.len(), 3);
        assert_eq!((r.events[0].frame, r.events[0].count, r.events[0].last_frame), (10, 3, Some(12)));
        assert_eq!(r.events[2].count, 1);
    }

    #[test]
    fn journal_plafonne_en_gardant_les_plus_recents() {
        let mut r = report();
        for i in 0..MAX_EVENTS + 5 {
            r.event("tick", &i.to_string());
        }
        assert_eq!(r.events.len(), MAX_EVENTS);
        assert_eq!(r.events_dropped, 5);
        assert_eq!(r.events[0].detail, "5");
    }

    #[test]
    fn json_compact_sans_champs_vides() {
        let mut r = report();
        r.record("ok", true);
        r.event("hit", "x");
        let json = serde_json::to_string(&r).unwrap();
        assert!(!json.contains("null") && !json.contains("count") && !json.contains("events_dropped"), "{json}");
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn chemin_par_defaut_sans_variable() {
        assert_eq!(report_path(None), "target/playbench/report.json");
    }

    #[test]
    fn la_variable_playbench_report_remplace_le_chemin() {
        assert_eq!(report_path(Some("x/r.json".into())), "x/r.json");
    }
}
