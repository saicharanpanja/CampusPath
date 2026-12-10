//! Tests mit dem echten Gebäude (Oettingenstraße 67).
//!
//! Der Graph kommt aus Tanimas Parser (`parser::build_graph`).
//! Das Laden dauert ein paar Sekunden, deshalb wird er nur einmal geladen
//! und alle Tests benutzen denselben Graphen.

use engine::find_path;
use parser::{BuildingGraph, build_graph};
use std::sync::OnceLock;

/// Die Pfade in der JSON (hier: `masks`) gehen von dort aus.
const PROJECT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// Lädt den Graphen beim ersten Aufruf, danach wird er nur noch zurückgegeben.
fn graph() -> &'static BuildingGraph {
    static GRAPH: OnceLock<BuildingGraph> = OnceLock::new();
    GRAPH.get_or_init(|| {
        std::env::set_current_dir(PROJECT_DIR).expect("in den Projektordner wechseln");
        build_graph("data/buildings/oett67.json")
            .expect("oett67.json laden")
            .0
    })
}

/// Ein paar echte Räume aus verschiedenen Teilen des Gebäudes.
const SAMPLE_ROOMS: [&str; 6] = ["A U101", "A U116", "U110", "B U103", "U122", "C U106"];

#[test]
fn real_building_loads() {
    let graph = graph();
    assert!(!graph.nodes.is_empty());
    for room in SAMPLE_ROOMS {
        assert!(graph.rooms.contains_key(room), "Raum {room} fehlt");
    }
}

#[test]
fn finds_route_between_real_rooms() {
    let graph = graph();
    let result = find_path(graph, "A U101", "C U106", false).expect("Weg muss existieren");

    // Der Weg beginnt an einer Tür von A U101 und endet an einer Tür von C U106.
    let first = result.nodes[0];
    let last = *result.nodes.last().unwrap();
    assert!(graph.rooms["A U101"].contains(&first));
    assert!(graph.rooms["C U106"].contains(&last));
    assert!(result.total_cost > 0);
}
