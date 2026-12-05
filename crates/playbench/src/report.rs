//! Rapport de scénario, pensé pour être lu par un agent (court !).

use bevy::prelude::*;
use serde::Serialize;

#[derive(Resource, Default, Debug, Serialize)]
pub struct Report {
    pub scenario: String,
    pub passed: bool,
    pub frames: u64,
    pub assertions: Vec<Assertion>,
    pub events: Vec<GameEvent>,
}

#[derive(Debug, Serialize)]
pub struct Assertion {
    pub frame: u64,
    pub expr: String,
    pub ok: bool,
    pub detail: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GameEvent {
    pub frame: u64,
    pub kind: String,
    pub detail: String,
}
