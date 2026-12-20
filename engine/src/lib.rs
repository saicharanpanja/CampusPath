//! Engine: findet den kürzesten Weg zwischen zwei Räumen im `BuildingGraph`.
//! Sprint 1: Gerüst, Ergebnis-Typ, Raum-Prüfung und `reconstruct_path`.
//! Sprint 2: A*-Suche in `find_path` mit `heuristic` (Luftlinie +
//!           Stockwerk-Unterschied), mehrere Türen pro Raum,
//!           `barrier_free` überspringt nicht barrierefreie Kanten.
//! Sprint 3: Tests mit dem echten Gebäude (`tests/real_building.rs`)
//!           und Beispiel `cargo run -p engine --example route`.
//! Sprint 4: Randfälle (Leerzeichen im Raumnamen, falsche Tür-IDs,
//!           sehr große Kosten), mehr Tests und `README.md`.
use parser::{BuildingGraph, EdgeKind, Node, NodeId};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Ergebnis einer Wegsuche.
#[derive(Debug, PartialEq)]
pub struct PathResult {
    pub nodes: Vec<NodeId>, // Ordered Start -> Goal
    pub total_cost: u32,    // Total weighted pixel cost
}

/// Sucht den kürzesten Weg von `start_room` nach `goal_room`.
///
/// Gibt `None` zurück, wenn ein Raum unbekannt ist oder kein Weg existiert.
/// Mit `barrier_free = true` werden nur barrierefreie Kanten (BF) benutzt.
pub fn find_path(
    graph: &BuildingGraph,
    start_room: &str,
    goal_room: &str,
    barrier_free: bool,
) -> Option<PathResult> {
    // Leerzeichen am Anfang und Ende ignorieren, z. B. " A001 " -> "A001".
    let start_room = start_room.trim();
    let goal_room = goal_room.trim();

    // Tür-Knoten der beiden Räume holen. `?` gibt sofort None zurück,
    // wenn es den Raum nicht gibt.
    let start_doors = graph.rooms.get(start_room)?;
    let goal_doors = graph.rooms.get(goal_room)?;

    // Ein Raum ohne Tür ist nicht erreichbar.
    if start_doors.is_empty() || goal_doors.is_empty() {
        return None;
    }
    // Eine Tür-ID, die es im Graphen nicht gibt, ist ein Fehler in den Daten.
    // Dann lieber kein Weg als ein Absturz.
    for &door in start_doors.iter().chain(goal_doors.iter()) {
        if door >= graph.nodes.len() {
            return None;
        }
    }
    // Start und Ziel sind derselbe Raum: Weg der Länge 0.
    if start_room == goal_room {
        return Some(PathResult {
            nodes: vec![start_doors[0]],
            total_cost: 0,
        });
    }
    // ----------------A*- Suche-----------------
    let node_count = graph.nodes.len();

    // cost[n]      = billigste bisher bekannte Kosten vom Start bis n
    // came_from[n] = Vorgänger von n auf diesem billigsten Weg
    // done[n]      = n ist fertig, seine Kosten ändern sich nicht mehr
    let mut cost = vec![u32::MAX; node_count];
    let mut came_from: Vec<Option<NodeId>> = vec![None; node_count];
    let mut done = vec![false; node_count];

    // Warteschlange: holt immer den Knoten mit der kleinsten Schätzung
    // "Kosten bis hier + Luftlinie bis zum Ziel" zuerst (A*).
    // `Reverse` dreht die Reihenfolge um, weil BinaryHeap sonst den
    // größten Wert zuerst liefert.
    let mut queue = BinaryHeap::new();

    // Alle Türen des Startraums sind mögliche Startpunkte (Kosten 0).
    for &door in start_doors {
        cost[door] = 0;
        let estimate = heuristic(&graph.nodes[door], goal_doors, &graph.nodes);
        queue.push(Reverse((estimate, door)));
    }

    while let Some(Reverse((_, current))) = queue.pop() {
        // Jeden Knoten nur einmal bearbeiten.
        if done[current] {
            continue;
        }
        done[current] = true;

        // Eine Tür des Zielraums erreicht: fertig.
        if goal_doors.contains(&current) {
            return Some(PathResult {
                nodes: reconstruct_path(&came_from, current),
                total_cost: cost[current],
            });
        }

        // Alle Nachbarn von `current` anschauen.
        for edge in &graph.nodes[current].edges {
            // Treppen usw. überspringen, wenn ein barrierefreier Weg gesucht wird.
            if barrier_free && matches!(edge.kind, EdgeKind::NBF) {
                continue;
            }
            // `saturating_add` bleibt bei u32::MAX stehen statt überzulaufen.
            let new_cost = cost[current].saturating_add(edge.weight);
            if new_cost < cost[edge.to] {
                cost[edge.to] = new_cost;
                came_from[edge.to] = Some(current);
                let estimate = heuristic(&graph.nodes[edge.to], goal_doors, &graph.nodes);
                queue.push(Reverse((new_cost.saturating_add(estimate), edge.to)));
            }
        }
    }

    // Warteschlange leer, aber Ziel nie erreicht: kein Weg.
    None
}

/// Geschätzte Kosten pro Stockwerk-Stufe für die Heuristik.
/// Der Parser zählt halbe Stockwerke (-2 = UG1, 0 = EG, 2 = OG1).
/// Eine Stufe kostet echt mindestens 125 (Aufzug), ein ganzes Stockwerk 250.
const MIN_FLOOR_COST: u32 = 125;

/// Schätzt die restlichen Kosten von `node` bis zur nächsten Ziel-Tür.
///
/// 3D-Schätzung: Luftlinie in Pixeln + Stockwerk-Unterschied mal
/// `MIN_FLOOR_COST`. Sie ist nie größer als der echte Weg,
/// deshalb findet A* trotzdem immer den kürzesten Weg.
fn heuristic(node: &Node, goals: &[NodeId], nodes: &[Node]) -> u32 {
    let mut best = u32::MAX;

    for &goal in goals {
        let goal_node = &nodes[goal];
        let dx = f64::from(node.x.abs_diff(goal_node.x));
        let dy = f64::from(node.y.abs_diff(goal_node.y));

        // Satz des Pythagoras. `as u32` rundet ab, so schätzen wir nie zu viel.
        let flat = (dx * dx + dy * dy).sqrt() as u32;

        // Stockwerk-Unterschied in halben Stockwerken, z. B. von -2 (UG1) nach 2 (OG1) = 4.
        let floors = u32::from(node.floor.abs_diff(goal_node.floor));
        let distance = flat + floors * MIN_FLOOR_COST;

        if distance < best {
            best = distance;
        }
    }
    best
}
/// Baut den Weg rückwärts vom Ziel zum Start zusammen.
///
/// `came_from[n]` sagt, von welchem Knoten wir zu `n` gekommen sind.
/// Der Startknoten hat `None`.
fn reconstruct_path(came_from: &[Option<NodeId>], goal: NodeId) -> Vec<NodeId> {
    let mut path = vec![goal];
    let mut current = goal;
    while let Some(previous) = came_from[current] {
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

    ///Neuer Knoten ohne Kanten
    fn new_node(id: NodeId, x: u32, y: u32, floor: i8) -> Node {
        Node {
            id,
            x,
            y,
            floor,
            edges: Vec::new(),
        }
    }

    // Kurznamen für die Tests: barrierefrei oder nicht.
    const BF: bool = true;
    const NBF: bool = false;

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
        nodes[a].edges.push(Edge {
            to: b,
            weight,
            kind: kind(barrier_free),
        });
        nodes[b].edges.push(Edge {
            to: a,
            weight,
            kind: kind(barrier_free),
        });
    }

    /// Test-Graph auf einem Stockwerk:
    ///
    /// ```text
    /// A001 (0) --15-- (1) --15-- A002 (2)
    ///                   \          |
    ///                  22 BF      15 BF
    ///                     \        |
    /// A001 (4) ---30 NBF--- A003 (3)
    ///
    /// Insel (5): keine Kanten
    /// ```
    /// A001 hat zwei Türen (0 und 4). Raum "Abstellraum" hat keine Tür.
    fn test_graph() -> BuildingGraph {
        let mut nodes = vec![
            new_node(0, 0, 0, 0),
            new_node(1, 15, 0, 0),
            new_node(2, 30, 0, 0),
            new_node(3, 30, 15, 0),
            new_node(4, 0, 15, 0),
            new_node(5, 90, 90, 0),
        ];
        connect(&mut nodes, 0, 1, 15, BF);
        connect(&mut nodes, 1, 2, 15, BF);
        connect(&mut nodes, 2, 3, 15, BF);
        connect(&mut nodes, 1, 3, 22, BF);
        connect(&mut nodes, 4, 3, 30, NBF);

        let mut rooms = HashMap::new();
        rooms.insert("A001".to_string(), vec![0, 4]);
        rooms.insert("A002".to_string(), vec![2]);
        rooms.insert("A003".to_string(), vec![3]);
        rooms.insert("Insel".to_string(), vec![5]);
        rooms.insert("Abstellraum".to_string(), vec![]);

        BuildingGraph { nodes, rooms }
    }

    // ---------- Sprint 1: Gerüst, Ergebnis-Typ, Raum-Prüfung und `reconstruct_path` ----------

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
    // ---------- Sprint 2: Suche ----------

    #[test]
    fn finds_shortest_path() {
        let graph = test_graph();
        let result = find_path(&graph, "A001", "A002", false);
        assert_eq!(
            result,
            Some(PathResult {
                nodes: vec![0, 1, 2],
                total_cost: 30,
            })
        );
    }

    // ---------- Sprint 2: Heuristik und A* ----------
    #[test]
    fn barrier_free_avoids_nbf_edges() {
        // Die Kante 4-3 ist NBF, also Umweg über Tür 0: 15 + 22 = 37.
        let graph = test_graph();
        let result = find_path(&graph, "A001", "A003", true);
        assert_eq!(
            result,
            Some(PathResult {
                nodes: vec![0, 1, 3],
                total_cost: 37,
            })
        );
    }

    #[test]
    fn uses_the_best_door() {
        // Von Tür 4 direkt zu A003 kostet 30, von Tür 0 aus kostet es 37.
        let graph = test_graph();
        let result = find_path(&graph, "A001", "A003", false);
        assert_eq!(
            result,
            Some(PathResult {
                nodes: vec![4, 3],
                total_cost: 30,
            })
        );
    }

    #[test]
    fn unreachable_room_gives_none() {
        let graph = test_graph();
        assert_eq!(find_path(&graph, "A001", "Insel", false), None);
    }

    #[test]
    fn heuristic_is_straight_line() {
        // (0,0) nach (30,40): Luftlinie 50.
        let nodes = vec![new_node(0, 0, 0, 0), new_node(1, 30, 40, 0)];
        assert_eq!(heuristic(&nodes[0], &[1], &nodes), 50);
    }
    #[test]
    fn heuristic_adds_floor_difference() {
        // Luftlinie 50 + 1 Stockwerk * 125 = 175.
        let nodes = vec![new_node(0, 0, 0, 0), new_node(1, 30, 40, 1)];
        assert_eq!(heuristic(&nodes[0], &[1], &nodes), 175);

        // Von UG (-2) nach EG Z (1): 3 Stockwerke * 125 = 375.
        let nodes = vec![new_node(0, 0, 0, -2), new_node(1, 0, 0, 1)];
        assert_eq!(heuristic(&nodes[0], &[1], &nodes), 375);
    }
    #[test]
    fn heuristic_takes_nearest_goal() {
        let nodes = vec![
            new_node(0, 0, 0, 0),
            new_node(1, 100, 0, 0),
            new_node(2, 20, 0, 0),
        ];
        assert_eq!(heuristic(&nodes[0], &[1, 2], &nodes), 20);
    }
    #[test]
    fn heuristic_is_zero_of_goals() {
        let nodes = vec![new_node(0, 15, 15, 0)];
        assert_eq!(heuristic(&nodes[0], &[0], &nodes), 0);
    }

    // 5x5-Raster mit 15 Pixel Abstand, gerade Kanten 15, schräge Kanten 22.
    // Eine Wand bei x = 2 (y = 0 bis 3), nur unten bei y = 4 ist eine Lücke.
    // Raum "Links" bei (0,0), Raum "Rechts" bei (4,0).
    fn grid_with_wall() -> BuildingGraph {
        let size = 5;
        let is_wall = |x: usize, y: usize| x == 2 && y < 4;
        let id = |x: usize, y: usize| y * size + x;

        let mut nodes = Vec::new();
        for y in 0..size {
            for x in 0..size {
                nodes.push(new_node(id(x, y), x as u32 * 15, y as u32 * 15, 0));
            }
        }

        for y in 0..size {
            for x in 0..size {
                if is_wall(x, y) {
                    continue;
                }
                // Nach rechts, nach unten und die zwei Diagonalen nach unten.
                if x + 1 < size && !is_wall(x + 1, y) {
                    connect(&mut nodes, id(x, y), id(x + 1, y), 15, BF);
                }
                if y + 1 < size && !is_wall(x, y + 1) {
                    connect(&mut nodes, id(x, y), id(x, y + 1), 15, BF);
                }
                if x + 1 < size && y + 1 < size && !is_wall(x + 1, y + 1) {
                    connect(&mut nodes, id(x, y), id(x + 1, y + 1), 22, BF);
                }
                if x > 0 && y + 1 < size && !is_wall(x - 1, y + 1) {
                    connect(&mut nodes, id(x, y), id(x - 1, y + 1), 22, BF);
                }
            }
        }

        let mut rooms = HashMap::new();
        rooms.insert("Links".to_string(), vec![id(0, 0)]);
        rooms.insert("Rechts".to_string(), vec![id(4, 0)]);

        BuildingGraph { nodes, rooms }
    }

    #[test]
    fn a_star_goes_around_the_wall() {
        // Bis zur Lücke (2,4): 2 schräg + 2 gerade = 74, zurück nach oben nochmal 74.
        let graph = grid_with_wall();
        let result = find_path(&graph, "Links", "Rechts", false).unwrap();
        assert_eq!(result.total_cost, 148);
        assert!(result.nodes.contains(&22)); // Knoten (2,4) = 4 * 5 + 2
    }

    // Zwei Stockwerke (0 und 1), Raum "Unten" und Raum "Oben".
    //
    // Stockwerk 1:  (3) Treppe oben --15-- Oben (5) --270-- (4) Aufzug oben
    //                    |                                    |
    //               300 NBF (Treppe)                     250 BF (Aufzug)
    //                    |                                    |
    // Stockwerk 0:  (1) Treppe unten --15-- Unten (0) --300-- (2) Aufzug unten
    fn two_floor_graph() -> BuildingGraph {
        let mut nodes = vec![
            new_node(0, 0, 0, 0),
            new_node(1, 15, 0, 0),
            new_node(2, 300, 0, 0),
            new_node(3, 15, 0, 1),
            new_node(4, 300, 0, 1),
            new_node(5, 30, 0, 1),
        ];
        connect(&mut nodes, 0, 1, 15, BF);
        connect(&mut nodes, 0, 2, 300, BF);
        connect(&mut nodes, 1, 3, 300, NBF); // Treppe
        connect(&mut nodes, 2, 4, 250, BF); // Aufzug
        connect(&mut nodes, 3, 5, 15, BF);
        connect(&mut nodes, 4, 5, 270, BF);

        let mut rooms = HashMap::new();
        rooms.insert("Unten".to_string(), vec![0]);
        rooms.insert("Oben".to_string(), vec![5]);

        BuildingGraph { nodes, rooms }
    }

    #[test]
    fn multi_floor_takes_stairs() {
        // Treppe: 15 + 300 + 15 = 330, Aufzug wäre 300 + 250 + 270 = 820.
        let graph = two_floor_graph();
        let result = find_path(&graph, "Unten", "Oben", false);
        assert_eq!(
            result,
            Some(PathResult {
                nodes: vec![0, 1, 3, 5],
                total_cost: 330,
            })
        );
    }

    #[test]
    fn multi_floor_barrier_free_takes_elevator() {
        // Treppe ist NBF, also muss der Aufzug genommen werden: 820.
        let graph = two_floor_graph();
        let result = find_path(&graph, "Unten", "Oben", true);
        assert_eq!(
            result,
            Some(PathResult {
                nodes: vec![0, 2, 4, 5],
                total_cost: 820,
            })
        );
    }

    // ---------- Sprint 4: Randfälle ----------

    #[test]
    fn spaces_around_room_names_are_ignored() {
        let graph = test_graph();
        let normal = find_path(&graph, "A001", "A002", false);
        let with_spaces = find_path(&graph, " A001 ", "  A002", false);
        assert!(normal.is_some());
        assert_eq!(normal, with_spaces);
    }

    #[test]
    fn invalid_door_id_gives_none() {
        // Tür 99 gibt es nicht, der Graph hat nur 6 Knoten.
        let mut graph = test_graph();
        graph.rooms.insert("Kaputt".to_string(), vec![99]);
        assert_eq!(find_path(&graph, "A001", "Kaputt", false), None);
        assert_eq!(find_path(&graph, "Kaputt", "A001", false), None);
        assert_eq!(find_path(&graph, "Kaputt", "Kaputt", false), None);
    }

    #[test]
    fn huge_weights_do_not_crash() {
        // 0 --(fast u32::MAX)-- 1 --100-- 2: Die Summe passt nicht in u32.
        let mut nodes = vec![
            new_node(0, 0, 0, 0),
            new_node(1, 15, 0, 0),
            new_node(2, 30, 0, 0),
        ];
        connect(&mut nodes, 0, 1, u32::MAX - 10, BF);
        connect(&mut nodes, 1, 2, 100, BF);
        let mut rooms = HashMap::new();
        rooms.insert("Start".to_string(), vec![0]);
        rooms.insert("Ziel".to_string(), vec![2]);
        let graph = BuildingGraph { nodes, rooms };

        // Kein Überlauf-Absturz, der Weg ist nur "zu teuer".
        assert_eq!(find_path(&graph, "Start", "Ziel", false), None);
    }

    #[test]
    fn rooms_sharing_a_door_cost_nothing() {
        // "Vorraum" benutzt dieselbe Tür (2) wie A002.
        let mut graph = test_graph();
        graph.rooms.insert("Vorraum".to_string(), vec![2]);
        let result = find_path(&graph, "A002", "Vorraum", false);
        assert_eq!(
            result,
            Some(PathResult {
                nodes: vec![2],
                total_cost: 0,
            })
        );
    }

    #[test]
    fn barrier_free_without_elevator_gives_none() {
        // Aufzug (Kante 2-4) entfernen: nur noch die Treppe verbindet die Stockwerke.
        let mut graph = two_floor_graph();
        graph.nodes[2].edges.retain(|edge| edge.to != 4);
        graph.nodes[4].edges.retain(|edge| edge.to != 2);

        // Barrierefrei gibt es keinen Weg mehr, normal geht es über die Treppe.
        assert_eq!(find_path(&graph, "Unten", "Oben", true), None);
        assert_eq!(
            find_path(&graph, "Unten", "Oben", false)
                .unwrap()
                .total_cost,
            330
        );
    }

    /// Prüft einen gefundenen Weg: Jeder Schritt ist eine echte Kante
    /// und die Kosten passen zusammen. Zwischen zwei Knoten kann es zwei
    /// Kanten geben (Treppe und Aufzug), deshalb nehmen wir die billigste
    /// erlaubte. Barrierefrei sind nur BF-Kanten erlaubt.
    fn check_path(graph: &BuildingGraph, result: &PathResult, barrier_free: bool) {
        let mut sum = 0;
        for pair in result.nodes.windows(2) {
            let edge = graph.nodes[pair[0]]
                .edges
                .iter()
                .filter(|edge| edge.to == pair[1])
                .filter(|edge| !barrier_free || matches!(edge.kind, EdgeKind::BF))
                .min_by_key(|edge| edge.weight)
                .expect("Schritt ohne erlaubte Kante");
            sum += edge.weight;
        }
        assert_eq!(sum, result.total_cost);
    }

    #[test]
    fn all_found_paths_are_valid() {
        // Alle Raum-Paare in allen Test-Graphen, normal und barrierefrei.
        for graph in [test_graph(), grid_with_wall(), two_floor_graph()] {
            for start in graph.rooms.keys() {
                for goal in graph.rooms.keys() {
                    for barrier_free in [false, true] {
                        if let Some(result) = find_path(&graph, start, goal, barrier_free) {
                            check_path(&graph, &result, barrier_free);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stairs_and_elevator_between_same_nodes() {
        // Treppe (NBF, 100) und Aufzug (BF, 150) verbinden dieselben zwei Knoten.
        let mut nodes = vec![new_node(0, 0, 0, 0), new_node(1, 0, 0, 2)];
        connect(&mut nodes, 0, 1, 100, NBF);
        connect(&mut nodes, 0, 1, 150, BF);
        let mut rooms = HashMap::new();
        rooms.insert("Unten".to_string(), vec![0]);
        rooms.insert("Oben".to_string(), vec![1]);
        let graph = BuildingGraph { nodes, rooms };

        // Normal die Treppe, barrierefrei der Aufzug, gleiche Knoten.
        let normal = find_path(&graph, "Unten", "Oben", false).unwrap();
        let barrier_free = find_path(&graph, "Unten", "Oben", true).unwrap();
        assert_eq!(normal.total_cost, 100);
        assert_eq!(barrier_free.total_cost, 150);
        assert_eq!(normal.nodes, barrier_free.nodes);
        check_path(&graph, &normal, false);
        check_path(&graph, &barrier_free, true);
    }

    #[test]
    fn works_on_a_large_grid() {
        // 100 x 100 = 10 000 Knoten, ohne Wände.
        let size = 100;
        let id = |x: usize, y: usize| y * size + x;
        let mut nodes = Vec::new();
        for y in 0..size {
            for x in 0..size {
                nodes.push(new_node(id(x, y), x as u32 * 15, y as u32 * 15, 0));
            }
        }
        for y in 0..size {
            for x in 0..size {
                if x + 1 < size {
                    connect(&mut nodes, id(x, y), id(x + 1, y), 15, BF);
                }
                if y + 1 < size {
                    connect(&mut nodes, id(x, y), id(x, y + 1), 15, BF);
                }
                if x + 1 < size && y + 1 < size {
                    connect(&mut nodes, id(x, y), id(x + 1, y + 1), 22, BF);
                }
            }
        }
        let mut rooms = HashMap::new();
        rooms.insert("Ecke1".to_string(), vec![id(0, 0)]);
        rooms.insert("Ecke2".to_string(), vec![id(size - 1, size - 1)]);
        let graph = BuildingGraph { nodes, rooms };

        // Von Ecke zu Ecke nur schräg: 99 Schritte * 22 = 2178.
        let result = find_path(&graph, "Ecke1", "Ecke2", false).unwrap();
        assert_eq!(result.total_cost, 2178);
        assert_eq!(result.nodes.len(), 100);
    }
}
