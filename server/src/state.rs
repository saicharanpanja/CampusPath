//! In-memory server state and startup building data.

use parser::{BuildingGraph, BuildingInfo};

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

pub struct BuildingData {
    pub graph: BuildingGraph,
    pub info: BuildingInfo,
    pub rooms: Vec<String>,
}

pub struct AppState {
    // Building ID from JSON (e.g. "gsp1", "oett67")
    pub buildings: HashMap<String, BuildingData>,
}

/// Loads every `*.json` building definition in `dir`, builds its graph,
/// and collects a deterministically sorted list of room names.
pub fn load_buildings(dir: impl AsRef<Path>) -> Result<AppState, Box<dyn Error>> {
    let mut json_paths: Vec<PathBuf> = Vec::new();

    for entry in fs::read_dir(dir.as_ref())? {
        let path = entry?.path();
        if path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("json") {
            json_paths.push(path);
        }
    }

    json_paths.sort();

    let mut buildings = HashMap::new();

    for path in json_paths {
        let (graph, info) = parser::build_graph(&path)?;

        let rooms = collect_sorted_rooms(&graph);

        match buildings.entry(info.id.clone()) {
            Entry::Occupied(_) => {
                return Err(format!("Duplicate building id '{}'", info.id).into());
            }
            Entry::Vacant(slot) => {
                slot.insert(BuildingData { graph, info, rooms });
            }
        }
    }

    Ok(AppState { buildings })
}

fn collect_sorted_rooms(graph: &BuildingGraph) -> Vec<String> {
    let mut rooms: Vec<String> = graph.rooms.keys().cloned().collect();
    rooms.sort();
    rooms
}
