//! In-memory server state and startup building data.
//!

use parser::BuildingGraph;
pub(crate) use parser::BuildingInfo;

use serde::Serialize;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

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

#[allow(dead_code)]
pub(crate) struct BuildingData {
    pub(crate) graph: BuildingGraph,
    pub(crate) info: BuildingInfo,
    pub(crate) rooms: Vec<RoomInfo>,
}

pub(crate) struct AppState {
    // Building ID from JSON (e.g. "gsp1", "oett67")
    pub(crate) buildings: HashMap<String, BuildingData>,
}

/// Loads every `*.json` building definition in `dir`, builds its graph,
/// and collects a deterministically sorted list of rooms and doors.
pub(crate) fn load_buildings(dir: impl AsRef<Path>) -> Result<AppState, Box<dyn Error>> {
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

fn collect_sorted_rooms(graph: &BuildingGraph) -> Vec<RoomInfo> {
    let mut rooms: Vec<RoomInfo> = graph
        .rooms
        .iter()
        .map(|(name, node_ids)| {
            let mut doors: Vec<Door> = node_ids
                .iter()
                .filter_map(|&id| graph.nodes.get(id))
                .map(|node| Door {
                    floor: node.floor,
                    x: node.x,
                    y: node.y,
                })
                .collect();

            doors.sort_by_key(|d| (d.floor, d.x, d.y));

            RoomInfo {
                name: name.clone(),
                doors,
            }
        })
        .collect();

    rooms.sort_by(|a, b| a.name.cmp(&b.name));

    rooms
}
