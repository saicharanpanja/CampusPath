// Engine: findet den kürzesten Weg zwischen zwei Räumen im `BuildingGraph`.
//
// Sprint 1: Gerüst, Ergebnis-Typ, Raum-Prüfung und `reconstruct_path`.
// (Schritt 2 von 3: `reconstruct_path` mit Tests)

use parser::BuildingGraph;

type NodeId = u32;

// Ergebnis einer Wegsuche.
#[derive(Debug, PartialEq)]
pub struct PathResult {
    pub nodes: Vec<NodeId>, // Ordered Start -> Goal
    pub total_cost: u32,    // Total weighted pixel cost
}

// Sucht den Weg von `start_room` nach `goal_room`.
//
// Gibt `None` zurück, wenn ein Raum unbekannt ist oder kein Weg existiert.
// Sprint 1: Nur die Raum-Prüfung ist fertig, die Suche kommt in Sprint 2..

pub fn find_path(
    graph: &BuildingGraph,
    start_room: &str,
    goal_room: &str,
    _barrier_free: bool,
) -> Option<PathResult> {
    // Tür-Knoten der beiden Räume holen. `?` gibt sofort None zurück,
    // wenn es den Raum nicht gibt.
    let start_doors = graph.rooms.get(start_room)?;
    let goal_doors = graph.rooms.get(goal_room)?;

    // Ein Raum ohne Tür ist nicht erreichbar.
    if start_doors.is_empty() || goal_doors.is_empty() {
        return None;
    }
    // Start und Ziel sind derselbe Raum: Weg der Länge 0.
    if start_room == goal_room {
        return Some(PathResult {
            nodes: vec![start_doors[0] as u32],
            total_cost: 0,
        });
    }
    // TODO Sprint 2: A*-Suche hier einbauen.
    None
}
// Baut den Weg rückwärts vom Ziel zum Start zusammen.
//
// `came_from[n]` sagt, von welchem Knoten wir zu `n` gekommen sind.
// Der Startknoten hat `None`.

#[allow(dead_code)] // wird ab Sprint 2 von find_path benutzt
fn reconstruct_path(came_from: &[Option<NodeId>], goal: NodeId) -> Vec<NodeId> {
    let mut path = vec![goal];
    let mut current = goal;

    while let Some(previous) = came_from[current as usize] {
        path.push(previous);
        current = previous;
    }

    path.reverse(); // jetzt Start -> Ziel
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use parser::{Edge, EdgeKind, Node};
    use std::collections::HashMap;

    //Neuer Knoten ohne Kanten
    fn new_node(id: NodeId, x: u32, y: u32, floor: i8) -> Node {
        Node {
            id: id as usize,
            x,
            y,
            floor,
            edges: Vec::new(),
        }
    }

    // Kurznamen für die Tests: barrierefrei oder nicht.
    const BF: bool = true;

    /// Erzeugt die passende EdgeKind.
    fn kind(barrier_free: bool) -> EdgeKind {
        if barrier_free {
            EdgeKind::BF
        } else {
            EdgeKind::NBF
        }
    }

    /// Verbindet zwei Knoten in beide Richtungen.
    fn connect(nodes: &mut [Node], a: NodeId, b: NodeId, weight: u32, barrier_free: bool) {
        nodes[a as usize].edges.push(Edge {
            to: b as usize,
            weight,
            kind: kind(barrier_free),
        });
        nodes[b as usize].edges.push(Edge {
            to: a as usize,
            weight,
            kind: kind(barrier_free),
        });
    }

    /// Kleiner Test-Graph auf einem Stockwerk:
    ///
    /// A001 (0) --15-- Flur (1) --15-- A002 (2)
    /// Raum "Abstellraum" hat keine Tür.
    fn test_graph() -> BuildingGraph {
        let mut nodes = vec![
            new_node(0, 0, 0, 0),
            new_node(1, 15, 0, 0),
            new_node(2, 30, 0, 0),
        ];
        connect(&mut nodes, 0, 1, 15, BF);
        connect(&mut nodes, 1, 2, 15, BF);

        let mut rooms = HashMap::new();
        rooms.insert("A001".to_string(), vec![0]);
        rooms.insert("A002".to_string(), vec![2]);
        rooms.insert("Abstellraum".to_string(), vec![]);

        BuildingGraph { nodes, rooms }
    }

    #[test]
    fn unknown_start_room_gives_none() {
        let graph = test_graph();
        assert_eq!(find_path(&graph, "X999", "A002", false), None);
    }

    #[test]
    fn unknown_goal_room_gives_none() {
        let graph = test_graph();
        assert_eq!(find_path(&graph, "A001", "X999", false), None);
    }

    #[test]
    fn room_without_door_gives_none() {
        let graph = test_graph();
        assert_eq!(find_path(&graph, "A001", "Abstellraum", false), None);
    }

    #[test]
    fn same_room_costs_nothing() {
        let graph = test_graph();
        let result = find_path(&graph, "A001", "A001", false);
        assert_eq!(
            result,
            Some(PathResult {
                nodes: vec![0],
                total_cost: 0,
            })
        );
    }

    #[test]
    fn reconstruct_path_follows_came_from() {
        // 0 -> 1 -> 2: Knoten 2 kam von 1, Knoten 1 kam von 0.
        let came_from = vec![None, Some(0), Some(1)];
        assert_eq!(reconstruct_path(&came_from, 2), vec![0, 1, 2]);
    }

    #[test]
    fn reconstruct_path_start_is_goal() {
        let came_from = vec![None, Some(0)];
        assert_eq!(reconstruct_path(&came_from, 0), vec![0]);
    }
}
