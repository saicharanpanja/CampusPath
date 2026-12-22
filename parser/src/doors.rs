//! Prüfung der Türen: Liegt jede Tür aus der JSON nah genug an ihrem Knoten?
//!
//! Beim Bauen des Graphen wird jede Tür auf den nächsten begehbaren Knoten
//! "gesnappt" (`map_rooms`). Steht eine Tür in der JSON an einer falschen Stelle
//! (z. B. Tippfehler bei den Koordinaten oder falsches Stockwerk), landet sie
//! auf einem Knoten weit weg, vielleicht sogar in einem ganz anderen Gang.
//! `check_doors` findet solche Türen.

use crate::{BuildingGraph, BuildingInfo, NodeId, find_closest_node};

/// So weit (in Pixeln) darf eine Tür höchstens von ihrem Knoten entfernt sein.
/// Bei oett67 liegen fast alle Türen unter 31 px, die weiteste bei 41 px.
pub const MAX_DOOR_DISTANCE: u32 = 50;

/// Eine Tür, die zu weit von ihrem Knoten entfernt ist (oder gar keinen hat).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MisplacedDoor {
    pub room: String,
    /// Stockwerk der Tür (halbe Stockwerke wie in `FloorInfo::floor`)
    pub floor: i8,
    /// Position der Tür in der JSON
    pub door: (u32, u32),
    /// Knoten, auf den die Tür gesnappt wurde (`None` = Stockwerk ohne Knoten)
    pub node: Option<NodeId>,
    /// Abstand Tür → Knoten in Pixeln (aufgerundet, `u32::MAX` ohne Knoten)
    pub distance: u32,
}

/// Prüft alle Türen aller Stockwerke.
///
/// Gibt die Türen zurück, die weiter als `max_distance` Pixel von ihrem Knoten
/// entfernt sind, sortiert nach Raumname. Leere Liste = alles in Ordnung.
pub fn check_doors(
    graph: &BuildingGraph,
    info: &BuildingInfo,
    max_distance: u32,
) -> Vec<MisplacedDoor> {
    let mut misplaced = Vec::new();

    for floor in &info.floors {
        for (room, doors) in &floor.rooms {
            for &door in doors {
                let node = find_closest_node(&graph.nodes, floor.floor, door);
                let distance = match node {
                    Some(id) => distance_to(graph, id, door),
                    None => u32::MAX,
                };

                if distance > max_distance {
                    misplaced.push(MisplacedDoor {
                        room: room.clone(),
                        floor: floor.floor,
                        door,
                        node,
                        distance,
                    });
                }
            }
        }
    }

    misplaced.sort_by(|a, b| a.room.cmp(&b.room).then(a.door.cmp(&b.door)));
    misplaced
}

/// Abstand zwischen Knoten `id` und einem Punkt in Pixeln, aufgerundet.
fn distance_to(graph: &BuildingGraph, id: NodeId, (x, y): (u32, u32)) -> u32 {
    let node = &graph.nodes[id];
    let dx = node.x.abs_diff(x) as f64;
    let dy = node.y.abs_diff(y) as f64;
    (dx * dx + dy * dy).sqrt().ceil() as u32
}

// ---------------------------------------------------------------------------
// Tests  (`cargo test -p parser`)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FloorInfo, Node};
    use std::collections::HashMap;

    /// Ein Stockwerk (0) mit zwei Knoten bei (0, 0) und (100, 0).
    fn graph() -> BuildingGraph {
        let node = |id: usize, x: u32| Node {
            id,
            x,
            y: 0,
            floor: 0,
            edges: Vec::new(),
        };
        BuildingGraph {
            nodes: vec![node(0, 0), node(1, 100)],
            rooms: HashMap::new(),
        }
    }

    /// Gebäude mit einem Stockwerk `floor` und den angegebenen Räumen.
    fn info(floor: i8, rooms: &[(&str, Vec<(u32, u32)>)]) -> BuildingInfo {
        let floor = FloorInfo {
            floor,
            label: "F".into(),
            map: String::new(),
            width: 0,
            height: 0,
            mask: String::new(),
            rooms: rooms
                .iter()
                .map(|(name, doors)| (name.to_string(), doors.clone()))
                .collect(),
            stairs: HashMap::new(),
            elevators: HashMap::new(),
        };
        BuildingInfo {
            floors: vec![floor],
            ..Default::default()
        }
    }

    #[test]
    fn doors_near_their_node_are_fine() {
        // 30 px neben Knoten 0 und 40 px neben Knoten 1
        let info = info(0, &[("R1", vec![(0, 30)]), ("R2", vec![(100, 40)])]);
        assert!(check_doors(&graph(), &info, MAX_DOOR_DISTANCE).is_empty());
    }

    #[test]
    fn door_far_away_is_found() {
        // R2 hat eine gute Tür und eine, die 300 px weit weg steht
        let info = info(
            0,
            &[("R1", vec![(0, 0)]), ("R2", vec![(100, 0), (100, 300)])],
        );
        let misplaced = check_doors(&graph(), &info, MAX_DOOR_DISTANCE);

        assert_eq!(
            misplaced,
            vec![MisplacedDoor {
                room: "R2".into(),
                floor: 0,
                door: (100, 300),
                node: Some(1),
                distance: 300,
            }]
        );
    }

    #[test]
    fn door_on_floor_without_nodes_is_found() {
        // Stockwerk 2 gibt es im Graphen nicht → Tür hat keinen Knoten
        let info = info(2, &[("R1", vec![(0, 0)])]);
        let misplaced = check_doors(&graph(), &info, MAX_DOOR_DISTANCE);

        assert_eq!(misplaced.len(), 1);
        assert_eq!(misplaced[0].node, None);
        assert_eq!(misplaced[0].distance, u32::MAX);
    }
}
