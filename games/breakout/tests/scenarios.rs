//! Scénarios de Breakout exécutés sans fenêtre, via le binaire du jeu.
//! Le scénario 02 doit échouer tant que le bug « balle sous la raquette » existe.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Scénarios qui échouent tant que leur bug n'est pas corrigé.
const EXPECTED_FAILURES: &[&str] = &["02_bug_balle_sous_raquette.rhai"];

/// Exécute le scénario ; renvoie (réussi, résumé du rapport).
fn run(path: &Path) -> (bool, String) {
    let report = std::env::temp_dir().join(format!("breakout-{}.json", path.file_stem().unwrap().display()));
    let out = Command::new(env!("CARGO_BIN_EXE_breakout"))
        .arg("--playbench")
        .arg(path)
        .env("PLAYBENCH_REPORT", &report)
        .output()
        .expect("lancement de breakout");
    (out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned())
}

fn scenarios() -> Vec<PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir("scenarios").unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rhai"))
        .collect();
    files.sort();
    files
}

#[test]
fn tous_les_scenarios_passent() {
    let files = scenarios();
    assert!(files.len() > EXPECTED_FAILURES.len());
    let wrong: Vec<String> = files.iter()
        .filter_map(|p| {
            let should_pass = !EXPECTED_FAILURES.contains(&p.file_name()?.to_str()?);
            let (passed, summary) = run(p);
            (passed != should_pass).then(|| format!("{} : doit réussir = {should_pass}, réussi = {passed}\n{summary}", p.display()))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
