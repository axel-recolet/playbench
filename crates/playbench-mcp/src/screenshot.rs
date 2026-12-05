//! Outil `screenshot` : exécute un script de mise en place puis capture l'écran
//! (jeu lancé avec `--window` pour avoir le rendu).

use crate::snapshot;

/// Nom du fichier image dans le dossier temporaire de l'exécution.
pub const FILE: &str = "shot.png";

/// Script exécuté : la mise en place, puis la capture dans `path`.
pub fn script(setup: Option<&str>, path: &str) -> String {
    let path = path.replace('\\', "\\\\").replace('"', "\\\"");
    snapshot::with_setup(setup, &format!("screenshot(\"{path}\");"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_apres_la_mise_en_place() {
        assert_eq!(script(Some("step(5);"), "C:/t/shot.png"), "step(5);\nscreenshot(\"C:/t/shot.png\");\n");
        assert_eq!(script(None, "a.png"), "screenshot(\"a.png\");\n");
    }

    #[test]
    fn chemin_echappe_pour_rhai() {
        assert_eq!(script(None, r"C:\t\a.png"), "screenshot(\"C:\\\\t\\\\a.png\");\n");
    }
}
