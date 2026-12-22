//! Tests mit dem echten Gebäude (Oettingenstraße 67).
//!
//! Der Graph kommt aus Tanimas Parser (`parser::build_graph`).
//! Das Laden dauert ein paar Sekunden, deshalb wird er nur einmal geladen
//! und alle Tests benutzen denselben Graphen.

use engine::find_path;
use parser::{BuildingGraph, EdgeKind, NodeId, build_graph};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

/// Die Pfade in der JSON (hier: `masks`) gehen von dort aus.
const PROJECT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// Lädt den Graphen beim ersten Aufruf, danach wird er nur noch zurückgegeben.
fn graph() -> &'static BuildingGraph {
    static GRAPH: OnceLock<BuildingGraph> = OnceLock::new();
    GRAPH.get_or_init(|| {
        std::env::set_current_dir(PROJECT_DIR).expect("in den Projektordner wechseln");
        build_graph("data/json/oett67.json")
            .expect("oett67.json laden")
            .0
    })
}

// Sucht die billigste erlaubte Kante von `a` nach `b`. `None`, wenn es keine gibt.
// Zwischen zwei Knoten kann es zwei Kanten geben (Treppe und Aufzug).
// Barrierefrei zählen nur BF-Kanten.
fn edge_between(
    graph: &BuildingGraph,
    a: NodeId,
    b: NodeId,
    barrier_free: bool,
) -> Option<&parser::Edge> {
    graph.nodes[a]
        .edges
        .iter()
        .filter(|edge| edge.to == b)
        .filter(|edge| !barrier_free || edge.kind == EdgeKind::BF)
        .min_by_key(|edge| edge.weight)
}

// Einfache Suche ohne Schätzung (Dijkstra), nur zum Vergleichen.
// Gibt die Kosten des kürzesten Wegs zurück.
fn plain_search(graph: &BuildingGraph, start: &str, goal: &str) -> Option<u32> {
    let goal_doors = &graph.rooms[goal];
    let mut cost = vec![u32::MAX; graph.nodes.len()];
    let mut queue = BinaryHeap::new();

    for &door in &graph.rooms[start] {
        cost[door] = 0;
        queue.push(Reverse((0, door)));
    }

    while let Some(Reverse((current_cost, current))) = queue.pop() {
        if current_cost > cost[current] {
            continue;
        }
        if goal_doors.contains(&current) {
            return Some(current_cost);
        }
        for edge in &graph.nodes[current].edges {
            let new_cost = current_cost + edge.weight;
            if new_cost < cost[edge.to] {
                cost[edge.to] = new_cost;
                queue.push(Reverse((new_cost, edge.to)));
            }
        }
    }

    None
}
/// Ein paar echte Räume aus verschiedenen Teilen des Gebäudes.
/// "A 001" liegt im EG, die anderen im UG1, so werden auch Wege über Stockwerke verglichen.
const SAMPLE_ROOMS: [&str; 7] = [
    "A U101", "A U116", "U110", "B U103", "U122", "C U106", "A 001",
];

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

#[test]
fn route_is_connected_and_cost_adds_up() {
    let graph = graph();
    let result = find_path(graph, "A U101", "C U106", false).unwrap();

    // Zwei Knoten hintereinander müssen durch eine Kante verbunden sein,
    // und die Summe ihrer Gewichte muss total_cost ergeben.
    let mut sum = 0;
    for pair in result.nodes.windows(2) {
        let edge = edge_between(graph, pair[0], pair[1], false).expect("Knoten nicht verbunden");
        sum += edge.weight;
    }
    assert_eq!(sum, result.total_cost);
}

#[test]
fn route_costs_the_same_in_both_directions() {
    let graph = graph();
    let there = find_path(graph, "A U116", "B U103", false).unwrap();
    let back = find_path(graph, "B U103", "A U116", false).unwrap();
    assert_eq!(there.total_cost, back.total_cost);
}

#[test]
fn barrier_free_route_uses_no_stairs() {
    let graph = graph();
    let normal = find_path(graph, "A U101", "C U106", false).unwrap();
    let barrier_free = find_path(graph, "A U101", "C U106", true).unwrap();

    // Barrierefrei kann nie billiger sein als normal.
    assert!(barrier_free.total_cost >= normal.total_cost);

    // Und auf dem barrierefreien Weg ist keine einzige NBF-Kante.
    for pair in barrier_free.nodes.windows(2) {
        let edge = edge_between(graph, pair[0], pair[1], true).unwrap();
        assert_eq!(edge.kind, EdgeKind::BF);
    }
}

#[test]
fn a_star_matches_plain_search() {
    // A* muss überall genau dieselben Kosten finden wie die Suche ohne Schätzung.
    let graph = graph();
    for start in SAMPLE_ROOMS {
        for goal in SAMPLE_ROOMS {
            if start == goal {
                continue;
            }
            let a_star = find_path(graph, start, goal, false).map(|r| r.total_cost);
            assert_eq!(
                a_star,
                plain_search(graph, start, goal),
                "{start} -> {goal}"
            );
        }
    }
}
#[test]
fn unknown_real_room_gives_none() {
    let graph = graph();
    assert_eq!(find_path(graph, "A U101", "X999", false), None);
}

#[test]
fn finds_route_across_floors() {
    // A 001 liegt im EG (Stockwerk 0), A U101 im UG1 (Stockwerk -2).
    let graph = graph();
    let normal = find_path(graph, "A 001", "A U101", false).unwrap();
    let barrier_free = find_path(graph, "A 001", "A U101", true).unwrap();

    for result in [&normal, &barrier_free] {
        let first = &graph.nodes[result.nodes[0]];
        let last = &graph.nodes[*result.nodes.last().unwrap()];
        assert_eq!(first.floor, 0);
        assert_eq!(last.floor, -2);
    }

    // Barrierefrei geht nur mit dem Aufzug, also ohne NBF-Kanten (Treppen).
    assert!(barrier_free.total_cost >= normal.total_cost);
    for pair in barrier_free.nodes.windows(2) {
        let edge = edge_between(graph, pair[0], pair[1], true).unwrap();
        assert_eq!(edge.kind, EdgeKind::BF);
    }
}

#[test]
fn every_room_is_reachable_from_the_entrance() {
    // Vom Eingang muss man jeden Raum mit einer Tür erreichen können.
    let graph = graph();
    let mut missing = Vec::new();
    for (room, doors) in &graph.rooms {
        if doors.is_empty() {
            continue;
        }
        if find_path(graph, "Ein/Ausgang", room, false).is_none() {
            missing.push(room.clone());
        }
    }
    assert!(missing.is_empty(), "Nicht erreichbar: {missing:?}");
}

#[test]
fn every_room_is_reachable_barrier_free() {
    // Auch mit Rollstuhl (nur Aufzug, keine Treppen) muss jeder Raum erreichbar sein.
    let graph = graph();
    let mut missing = Vec::new();
    for (room, doors) in &graph.rooms {
        if doors.is_empty() {
            continue;
        }
        if find_path(graph, "Ein/Ausgang", room, true).is_none() {
            missing.push(room.clone());
        }
    }
    assert!(missing.is_empty(), "Nicht erreichbar: {missing:?}");
}
