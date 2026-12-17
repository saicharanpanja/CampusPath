//! Erreichbarkeitsprüfung für den fertigen Graphen.
//!
//! Startet in einem Raum (z. B. dem Eingang aus `BuildingInfo::default_start`) und
//! läuft per Breitensuche (BFS) über die Kanten. Danach ist klar:
//! * welche Knoten man von dort aus erreichen kann,
//! * welche Räume nicht erreichbar sind. Das liegt meistens an den Daten,
//!   z. B. an einer Lücke im Gang in der Maske oder an einer Tür mit falschen Koordinaten.

use std::collections::VecDeque;

use crate::{BuildingGraph, EdgeKind, NodeId};

/// Ergebnis von `check_reachability`.
#[derive(Debug, Clone)]
pub struct ReachabilityReport {
    /// Raum, in dem die Suche gestartet ist.
    pub start_room: String,
    /// `true`, wenn nur barrierefreie Kanten (BF) benutzt wurden.
    pub barrier_free: bool,
    /// `reachable[id]` ist `true`, wenn Knoten `id` vom Startraum aus erreichbar ist.
    pub reachable: Vec<bool>,
    /// Räume, von denen keine einzige Tür erreichbar ist (alphabetisch sortiert).
    pub unreachable_rooms: Vec<String>,
}

impl ReachabilityReport {
    /// `true`, wenn alle Räume vom Startraum aus erreichbar sind.
    pub fn all_rooms_reachable(&self) -> bool {
        self.unreachable_rooms.is_empty()
    }

    /// Alle Knoten, die vom Startraum aus nicht erreichbar sind
    /// (z. B. um sie im Debug-Bild farbig zu markieren).
    pub fn unreachable_nodes(&self) -> Vec<NodeId> {
        (0..self.reachable.len())
            .filter(|&id| !self.reachable[id])
            .collect()
    }
}

/// Prüft, welche Knoten und Räume vom Raum `start_room` aus erreichbar sind.
///
/// * Start sind alle Knoten an den Türen des Startraums.
/// * Von dort wird per BFS über die Kanten gelaufen.
/// * `barrier_free = false`: alle Kanten (BF und NBF, also auch Treppen).
/// * `barrier_free = true`: nur barrierefreie Kanten (BF), wie `barrier_free`
///   in der Engine. So sieht man, welche Räume man z. B. mit Rollstuhl
///   nicht erreicht.
/// * Ein Raum gilt als erreichbar, wenn mindestens eine seiner Türen erreichbar ist.
///
/// Gibt einen Fehler zurück, wenn es den Startraum im Graphen nicht gibt.
pub fn check_reachability(
    graph: &BuildingGraph,
    start_room: &str,
    barrier_free: bool,
) -> Result<ReachabilityReport, String> {
    let start_nodes = graph
        .rooms
        .get(start_room)
        .ok_or_else(|| format!("Startraum {start_room} gibt es nicht im Graphen"))?;

    // BFS: alle Startknoten in die Warteschlange, dann Nachbarn Schritt für Schritt
    let mut reachable = vec![false; graph.nodes.len()];
    let mut queue: VecDeque<NodeId> = VecDeque::new();

    for &id in start_nodes {
        if !reachable[id] {
            reachable[id] = true;
            queue.push_back(id);
        }
    }

    while let Some(id) = queue.pop_front() {
        for edge in &graph.nodes[id].edges {
            // Barrierefrei: Treppen (NBF) überspringen
            if barrier_free && edge.kind == EdgeKind::NBF {
                continue;
            }
            if !reachable[edge.to] {
                reachable[edge.to] = true;
                queue.push_back(edge.to);
            }
        }
    }

    // Räume, bei denen keine Tür erreicht wurde
    let mut unreachable_rooms: Vec<String> = graph
        .rooms
        .iter()
        .filter(|(_, doors)| !doors.iter().any(|&id| reachable[id]))
        .map(|(name, _)| name.to_string())
        .collect();
    unreachable_rooms.sort();

    Ok(ReachabilityReport {
        start_room: start_room.to_string(),
        barrier_free,
        reachable,
        unreachable_rooms,
    })
}

// ---------------------------------------------------------------------------
// Tests  (`cargo test -p parser`)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Edge, EdgeKind, Node};

    /// Baut einen kleinen Graphen ohne Bilder.
    /// * `links`: Paare von Knoten, die in beide Richtungen verbunden werden
    /// * `rooms`: Raumname + Knoten an seinen Türen
    fn graph(
        node_count: usize,
        links: &[(NodeId, NodeId, EdgeKind)],
        rooms: &[(&str, Vec<NodeId>)],
    ) -> BuildingGraph {
        let mut nodes: Vec<Node> = (0..node_count)
            .map(|id| Node {
                id,
                x: id as u32 * 15,
                y: 0,
                floor: 0,
                edges: Vec::new(),
            })
            .collect();
        for &(a, b, kind) in links {
            nodes[a].edges.push(Edge {
                to: b,
                weight: 15,
                kind,
            });
            nodes[b].edges.push(Edge {
                to: a,
                weight: 15,
                kind,
            });
        }
        let rooms = rooms
            .iter()
            .map(|(name, ids)| (name.to_string(), ids.clone()))
            .collect();
        BuildingGraph { nodes, rooms }
    }

    #[test]
    fn all_rooms_reachable_in_connected_graph() {
        // Kette 0 - 1 - 2 - 3, die letzte Kante ist eine Treppe (NBF)
        let g = graph(
            4,
            &[
                (0, 1, EdgeKind::BF),
                (1, 2, EdgeKind::BF),
                (2, 3, EdgeKind::NBF),
            ],
            &[("Eingang", vec![0]), ("R1", vec![3])],
        );
        let report = check_reachability(&g, "Eingang", false).unwrap();

        assert!(report.all_rooms_reachable());
        assert!(report.unreachable_nodes().is_empty());
        assert_eq!(report.start_room, "Eingang");
    }

    #[test]
    fn island_is_found() {
        // 0 - 1 hängt am Eingang, 2 - 3 ist eine abgeschnittene "Insel"
        let g = graph(
            4,
            &[(0, 1, EdgeKind::BF), (2, 3, EdgeKind::BF)],
            &[("Eingang", vec![0]), ("R1", vec![1]), ("R2", vec![3])],
        );
        let report = check_reachability(&g, "Eingang", false).unwrap();

        assert!(!report.all_rooms_reachable());
        assert_eq!(report.unreachable_rooms, vec!["R2"]);
        assert_eq!(report.unreachable_nodes(), vec![2, 3]);
    }

    #[test]
    fn room_with_one_reachable_door_is_reachable() {
        // R1 hat zwei Türen: eine bei Knoten 1 (erreichbar), eine auf der Insel (3)
        let g = graph(
            4,
            &[(0, 1, EdgeKind::BF), (2, 3, EdgeKind::BF)],
            &[("Eingang", vec![0]), ("R1", vec![1, 3])],
        );
        let report = check_reachability(&g, "Eingang", false).unwrap();

        assert!(report.all_rooms_reachable());
    }

    #[test]
    fn barrier_free_skips_stairs() {
        // 0 - 1 normaler Gang, 1 - 2 nur über eine Treppe (NBF)
        let g = graph(
            3,
            &[(0, 1, EdgeKind::BF), (1, 2, EdgeKind::NBF)],
            &[("Eingang", vec![0]), ("R1", vec![1]), ("R2", vec![2])],
        );

        // Mit Treppen: alles erreichbar
        let normal = check_reachability(&g, "Eingang", false).unwrap();
        assert!(normal.all_rooms_reachable());
        assert!(!normal.barrier_free);

        // Barrierefrei: R2 hinter der Treppe nicht
        let bf = check_reachability(&g, "Eingang", true).unwrap();
        assert!(bf.barrier_free);
        assert_eq!(bf.unreachable_rooms, vec!["R2"]);
        assert_eq!(bf.unreachable_nodes(), vec![2]);
    }

    #[test]
    fn unknown_start_room_is_an_error() {
        let g = graph(1, &[], &[("Eingang", vec![0])]);
        assert!(check_reachability(&g, "Gibt es nicht", false).is_err());
    }
}
