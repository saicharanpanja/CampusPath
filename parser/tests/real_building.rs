//! Tests mit dem echten Gebäude (Oettingenstraße 67), auf allen Stockwerken.
//!
//! * Alle Räume sind vom Eingang aus erreichbar (normal und barrierefrei).
//! * Jedes Stockwerk mit Räumen hängt am Rest des Gebäudes.
//! * Jede Tür liegt nah an ihrem Knoten (keine falsch eingetragenen Türen).
//! * Es gibt Routen auf jedem Stockwerk und zwischen den Stockwerken.
//! * Räume mit mehreren Türen werden über die nächste Tür erreicht.
//! * Barrierefreie Routen benutzen keine Treppen.
//!
//! Stockwerke ohne Räume in der JSON (Daten noch nicht eingetragen) werden
//! übersprungen und nur gemeldet.
//!
//! Die Routen kommen aus der Engine (`engine::find_path`).

use engine::find_path;
use parser::{
    BuildingGraph, BuildingInfo, EdgeKind, FloorInfo, MAX_DOOR_DISTANCE, NodeId, build_graph,
    check_doors, check_reachability,
};
use std::sync::OnceLock;

/// Die Pfade in der JSON (hier: `masks`) gehen vom Projektordner aus.
const PROJECT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const JSON: &str = "data/json/oett67.json";

/// Lädt Graph + Infos nur einmal, alle Tests benutzen dasselbe Ergebnis.
fn building() -> &'static (BuildingGraph, BuildingInfo) {
    static BUILDING: OnceLock<(BuildingGraph, BuildingInfo)> = OnceLock::new();
    BUILDING.get_or_init(|| {
        std::env::set_current_dir(PROJECT_DIR).expect("in den Projektordner wechseln");
        build_graph(JSON).expect("oett67.json laden")
    })
}

/// Startraum aus der JSON (der Eingang).
fn entrance() -> &'static str {
    let (_, info) = building();
    assert!(
        !info.default_start.is_empty(),
        "default_start fehlt in der JSON"
    );
    &info.default_start
}

/// Stockwerke, für die es schon Räume in der JSON gibt.
fn floors_with_rooms() -> Vec<&'static FloorInfo> {
    let (_, info) = building();
    info.floors
        .iter()
        .filter(|f| {
            if f.rooms.is_empty() {
                eprintln!("Hinweis: {} ({}) hat noch keine Räume", f.label, f.floor);
            }
            !f.rooms.is_empty()
        })
        .collect()
}

/// Räume eines Stockwerks, alphabetisch sortiert (damit die Tests immer gleich laufen).
fn room_names(floor: &FloorInfo) -> Vec<&str> {
    let mut names: Vec<&str> = floor.rooms.keys().map(|s| s.as_str()).collect();
    names.sort();
    names
}

/// Art der Kante zwischen zwei aufeinanderfolgenden Knoten einer Route (BF oder NBF).
/// Gibt es mehrere (z. B. Treppe und Aufzug zwischen denselben Knoten), zählt die
/// billigste erlaubte, genau wie bei A*. Barrierefrei sind nur BF-Kanten erlaubt.
fn edge_kind(graph: &BuildingGraph, a: NodeId, b: NodeId, barrier_free: bool) -> EdgeKind {
    graph.nodes[a]
        .edges
        .iter()
        .filter(|e| e.to == b)
        .filter(|e| !barrier_free || e.kind == EdgeKind::BF)
        .min_by_key(|e| e.weight)
        .unwrap_or_else(|| panic!("keine erlaubte Kante zwischen {a} und {b}"))
        .kind
}

// ---------------------------------------------------------------------------
// Erreichbarkeit
// ---------------------------------------------------------------------------

#[test]
fn all_rooms_are_reachable_from_the_entrance() {
    let (graph, _) = building();
    for barrier_free in [false, true] {
        let report = check_reachability(graph, entrance(), barrier_free).unwrap();
        assert!(
            report.all_rooms_reachable(),
            "barrierefrei = {barrier_free}, nicht erreichbar: {:?}",
            report.unreachable_rooms
        );
    }
}

#[test]
fn every_floor_has_nodes() {
    // 0 Knoten heißt: Maske leer oder falsch eingefärbt
    let (graph, info) = building();
    for floor in &info.floors {
        let count = graph
            .nodes
            .iter()
            .filter(|n| n.floor == floor.floor)
            .count();
        assert!(
            count > 0,
            "{} ({}) hat keine Knoten",
            floor.label,
            floor.floor
        );
    }
}

#[test]
fn every_floor_with_rooms_is_connected() {
    let (graph, _) = building();
    let report = check_reachability(graph, entrance(), false).unwrap();

    for floor in floors_with_rooms() {
        let reachable_here = graph
            .nodes
            .iter()
            .any(|n| n.floor == floor.floor && report.reachable[n.id]);
        assert!(
            reachable_here,
            "{} ({}) ist vom Eingang aus gar nicht erreichbar",
            floor.label, floor.floor
        );
    }
}

// ---------------------------------------------------------------------------
// Türen
// ---------------------------------------------------------------------------

#[test]
fn every_door_snaps_close_to_its_position() {
    let (graph, info) = building();
    let misplaced = check_doors(graph, info, MAX_DOOR_DISTANCE);
    assert!(
        misplaced.is_empty(),
        "Türen weiter als {MAX_DOOR_DISTANCE} px von ihrem Knoten: {misplaced:#?}"
    );
}

#[test]
fn rooms_with_more_doors_use_the_closest_door() {
    // Für jeden Raum mit mehreren Türen:
    // Die Route Eingang → Raum muss genauso viel kosten wie die billigste Route
    // zu einer einzelnen Tür. Dafür bekommt der Raum in einer Kopie des Graphen
    // nacheinander immer nur eine seiner Türen.
    let (graph, _) = building();
    let mut single_door = graph.clone();

    let mut checked = 0;
    for floor in floors_with_rooms() {
        for room in room_names(floor) {
            let doors = graph.rooms[room].clone();
            if doors.len() < 2 {
                continue;
            }

            let best = find_path(graph, entrance(), room, false)
                .unwrap_or_else(|| panic!("keine Route zu {room}"));

            let cheapest_single = doors
                .iter()
                .filter_map(|&door| {
                    single_door.rooms.insert(room.to_string(), vec![door]);
                    find_path(&single_door, entrance(), room, false).map(|r| r.total_cost)
                })
                .min()
                .unwrap();
            single_door.rooms.insert(room.to_string(), doors.clone());

            assert_eq!(best.total_cost, cheapest_single, "{room}");
            // Die Route endet an einer der Türen des Raums
            assert!(doors.contains(best.nodes.last().unwrap()), "{room}");
            checked += 1;
        }
    }
    assert!(checked > 0, "kein Raum mit mehreren Türen gefunden");
}

// ---------------------------------------------------------------------------
// Routen
// ---------------------------------------------------------------------------

#[test]
fn route_on_every_floor() {
    // Erster und letzter Raum (alphabetisch) jedes Stockwerks
    let (graph, _) = building();
    for floor in floors_with_rooms() {
        let names = room_names(floor);
        let (start, goal) = (names[0], names[names.len() - 1]);

        let route = find_path(graph, start, goal, false)
            .unwrap_or_else(|| panic!("{}: keine Route {start} → {goal}", floor.label));
        assert!(route.total_cost > 0, "{start} → {goal}");
    }
}

#[test]
fn route_between_floors() {
    // Von jedem Stockwerk zum nächsthöheren (normal und barrierefrei)
    let (graph, _) = building();
    let floors = floors_with_rooms();

    for pair in floors.windows(2) {
        let (lower, upper) = (pair[0], pair[1]);
        let start = room_names(lower)[0];
        let goal = room_names(upper)[0];

        for barrier_free in [false, true] {
            let route = find_path(graph, start, goal, barrier_free).unwrap_or_else(|| {
                panic!("keine Route {start} → {goal} (barrierefrei = {barrier_free})")
            });
            let visited: Vec<i8> = route
                .nodes
                .iter()
                .map(|&id| graph.nodes[id].floor)
                .collect();
            assert!(visited.contains(&lower.floor), "{start} → {goal}");
            assert!(visited.contains(&upper.floor), "{start} → {goal}");
        }
    }
}

#[test]
fn barrier_free_routes_use_no_stairs() {
    // Vom Eingang zum ersten Raum jedes Stockwerks, nur über BF-Kanten
    let (graph, _) = building();
    for floor in floors_with_rooms() {
        let goal = room_names(floor)[0];
        let normal = find_path(graph, entrance(), goal, false).unwrap();
        let route = find_path(graph, entrance(), goal, true)
            .unwrap_or_else(|| panic!("keine barrierefreie Route zu {goal}"));

        // Barrierefrei kann nie billiger sein als normal
        assert!(route.total_cost >= normal.total_cost, "{goal}");
        for step in route.nodes.windows(2) {
            assert_eq!(
                edge_kind(graph, step[0], step[1], true),
                EdgeKind::BF,
                "Treppe auf dem Weg zu {goal}"
            );
        }
    }
}
