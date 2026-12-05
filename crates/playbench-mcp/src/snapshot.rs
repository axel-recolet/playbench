//! Outil `snapshot` : exécute un script de mise en place puis `snapshot()`,
//! et ne renvoie que le texte de l'état (plus court que le rapport complet).

/// Script exécuté : la mise en place de l'agent, puis la capture d'état.
pub fn script(setup: Option<&str>) -> String {
    with_setup(setup, "snapshot();")
}

/// `setup` (optionnel, `;` final facultatif) suivi de l'appel `call`.
pub fn with_setup(setup: Option<&str>, call: &str) -> String {
    match setup.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => format!("{};\n{call}\n", s.trim_end_matches(';')),
        None => format!("{call}\n"),
    }
}

/// Texte du dernier événement `snapshot` du rapport ; `None` si le résultat
/// n'est pas un rapport réussi (on renvoie alors le résultat tel quel).
pub fn extract(result: &str) -> Option<String> {
    let report: serde_json::Value = serde_json::from_str(result).ok()?;
    if report["passed"] != true {
        return None;
    }
    let events = report["events"].as_array()?;
    let last = events.iter().rev().find(|e| e["kind"] == "snapshot")?;
    last["detail"].as_str().map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sans_mise_en_place_on_capture_seulement() {
        assert_eq!(script(None), "snapshot();\n");
    }

    #[test]
    fn la_mise_en_place_precede_la_capture() {
        assert_eq!(script(Some("step(10)")), "step(10);\nsnapshot();\n");
    }

    #[test]
    fn on_extrait_le_dernier_snapshot() {
        let r = r#"{"passed":true,"events":[
            {"frame":0,"kind":"snapshot","detail":"a"},
            {"frame":3,"kind":"key","detail":"x"},
            {"frame":5,"kind":"snapshot","detail":"player pos=(1,2)"}]}"#;
        assert_eq!(extract(r).as_deref(), Some("player pos=(1,2)"));
    }

    #[test]
    fn rapport_en_echec_ou_erreur_non_extraits() {
        let failed = r#"{"passed":false,"events":[{"frame":0,"kind":"snapshot","detail":"a"}]}"#;
        assert_eq!(extract(failed), None);
        assert_eq!(extract("ERREUR : le jeu n'a pas produit de rapport."), None);
    }
}
