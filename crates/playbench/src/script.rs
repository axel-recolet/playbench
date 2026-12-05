//! Exécution d'un scénario Rhai : le script pilote directement la boucle
//! du jeu (`App::update`), de façon synchrone et donc déterministe.

use crate::api;
use crate::report::{Report, report_path};
use bevy::prelude::*;
use std::{cell::RefCell, path::Path, rc::Rc};

pub(crate) type Shared = Rc<RefCell<Session>>;

/// État partagé entre les fonctions Rhai.
pub(crate) struct Session {
    pub app: App,
    pub report: Report,
    pub invariants: Vec<crate::api_invariant::Invariant>,
    /// Moteur et AST du script en cours (pour vérifier les invariants).
    pub runtime: Option<crate::api_invariant::Runtime>,
}

/// Exécute `code` sur `app` et renvoie le rapport.
pub fn run_script(mut app: App, name: &str, code: &str) -> Report {
    app.finish();
    app.cleanup();
    app.update(); // démarrage : Startup, aucun tick fixe.
    let report = Report { scenario: name.into(), passed: true, ..default() };
    let session = Rc::new(RefCell::new(Session { app, report, invariants: vec![], runtime: None }));
    let engine = Rc::new(api::engine(&session));
    let result = engine.compile(code).map_err(Into::into).and_then(|ast| {
        let ast = Rc::new(ast);
        session.borrow_mut().runtime = Some((engine.clone(), ast.clone()));
        engine.run_ast(&ast)
    });
    let mut s = session.borrow_mut();
    s.runtime = None; // casse le cycle session -> moteur -> session.
    if let Err(e) = result {
        s.report.fail(&e.to_string());
        crate::api_ascii::on_failure(&mut s);
    }
    std::mem::take(&mut s.report)
}

/// Runner Bevy du mode scénario : exécute le fichier, écrit le rapport, sort.
pub(crate) fn run_file(app: App, path: &Path) -> AppExit {
    let name = path.display().to_string();
    let report = match std::fs::read_to_string(path) {
        Ok(code) => run_script(app, &name, &code),
        Err(e) => {
            let mut r = Report { scenario: name, ..default() };
            r.fail(&format!("lecture impossible : {e}"));
            r
        }
    };
    if let Err(e) = report.write(&report_path(std::env::var("PLAYBENCH_REPORT").ok())) {
        eprintln!("playbench : écriture du rapport impossible : {e}");
    }
    println!("{}", report.summary());
    if report.passed { AppExit::Success } else { AppExit::error() }
}
