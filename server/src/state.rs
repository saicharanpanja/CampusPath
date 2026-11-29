//! In-memory server state and startup building data.

#![allow(dead_code)]

use serde::Serialize;
use std::collections::HashMap;

// Temporary stubs until `parser` exports the real types
// pub(crate) use parser::{BuildingGraph, BuildingInfo};
#[derive(Clone, Serialize)]
pub(crate) struct BuildingInfo {}
pub(crate) struct BuildingGraph {}

#[derive(Clone, Serialize)]
struct Door {
    floor: i8,
    x: u32,
    y: u32,
}

#[derive(Clone, Serialize)]
pub(crate) struct RoomInfo {
    name: String,
    doors: Vec<Door>,
}

pub(crate) struct BuildingData {
    pub(crate) graph: BuildingGraph,
    pub(crate) info: BuildingInfo,
    pub(crate) rooms: Vec<RoomInfo>,
}

pub(crate) struct AppState {
    pub(crate) buildings: HashMap<String, BuildingData>,
}
