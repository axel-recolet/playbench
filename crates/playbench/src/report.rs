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
}

#[derive(Debug, Serialize)]
pub struct Assertion {
    pub frame: u64,
    pub expr: String,
    pub ok: bool,
    pub detail: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LogEntry {
    pub frame: u64,
    pub kind: String,
    pub detail: String,
}

impl Report {
    /// Enregistre une assertion ; le rapport échoue dès qu'une assertion échoue.
    pub fn record(&mut self, expr: &str, ok: bool) {
        self.passed &= ok;
        let frame = self.frames;
        self.assertions.push(Assertion { frame, expr: expr.into(), ok, detail: None });
    }

    /// Enregistre une erreur fatale du script (ex. erreur Rhai).
    pub fn fail(&mut self, detail: &str) {
        self.passed = false;
        self.event("script_error", detail);
    }

    /// Ajoute un événement au journal.
    pub fn event(&mut self, kind: &str, detail: &str) {
        let frame = self.frames;
        let (kind, detail) = (kind.into(), detail.into());
        self.events.push(LogEntry { frame, kind, detail });
    }

    /// Les `n` derniers événements du jeu (hors snapshots et erreurs), une ligne chacun.
    fn last_game_events(&self, n: usize) -> String {
        let game: Vec<&LogEntry> =
            self.events.iter().filter(|e| !matches!(e.kind.as_str(), "snapshot" | "script_error")).collect();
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
        std::fs::write(path, serde_json::to_string_pretty(self)?)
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
        out
    }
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
