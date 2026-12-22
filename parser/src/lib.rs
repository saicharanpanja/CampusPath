//! CampusPath – Parser
//!
//! Liest die Gebäude-JSON (z. B. `oett67_ug1.json`) und die Laufweg-Masken (PNG)
//! und baut daraus einen Graphen, auf dem die Engine A* laufen lassen kann.
//!
//! Ablauf von `build_graph`:
//! 1. `load_json`: JSON einlesen → `BuildingInfo`
//! 2. `parse_floor`: pro Stockwerk die Maske rastern (alle STEP_SIZE px ein Knoten)
//!    und Nachbarn in 8 Richtungen verbinden
//! 3. `connect_floors`: Treppen (NBF) und Aufzüge (BF) zwischen Stockwerken verbinden
//! 4. `map_rooms`: jede Raumtür auf den nächsten begehbaren Knoten "snappen"
//! 5. `find_closest_node`: Hilfsfunktion, nächster Knoten zu einer Pixelkoordinate
//!
//! Danach kann `check_reachability` (Datei `reachability.rs`) prüfen, ob alle Räume
//! vom Startraum aus erreichbar sind, und `check_doors` (Datei `doors.rs`), ob jede
//! Tür nah genug an ihrem Knoten liegt.

use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

mod doors;
mod reachability;
pub use doors::{MAX_DOOR_DISTANCE, MisplacedDoor, check_doors};
pub use reachability::{ReachabilityReport, check_reachability};

// ---------------------------------------------------------------------------
// Konstanten
// ---------------------------------------------------------------------------

/// Abstand der Rasterpunkte in Pixeln.
pub const STEP_SIZE: u32 = 15;
/// Gewicht einer geraden Kante (= STEP_SIZE).
pub const WEIGHT_STRAIGHT: u32 = STEP_SIZE;
/// Gewicht einer diagonalen Kante (≈ 15 · √2, laut Team-Vorgabe 22).
pub const WEIGHT_DIAGONAL: u32 = 22;
/// Ein Knoten gilt als "an der Wand", wenn im Umkreis von so vielen Pixeln
/// (in x- und y-Richtung) ein nicht begehbarer Pixel liegt.
pub const WALL_DISTANCE: u32 = 10;
/// Kleine Strafe auf das Gewicht einer Kante, wenn einer ihrer beiden Knoten
/// an der Wand liegt. Dadurch ist der Weg durch die Gangmitte für A* billiger
/// als der gleich lange Weg an der Wand entlang.
pub const WALL_PENALTY: u32 = 5;
/// Treppe: Gewicht pro halbem Stockwerk (ganzes Stockwerk = 300).
pub const STAIRS_WEIGHT_PER_HALF_FLOOR: u32 = 150;
/// Aufzug: Gewicht pro halbem Stockwerk (ganzes Stockwerk = 250).
pub const ELEVATOR_WEIGHT_PER_HALF_FLOOR: u32 = 125;
/// Farben in der Maske (weißer Hintergrund):
/// * SCHWARZ = Laufweg (barrierefrei)
/// * ROT = Treppe innerhalb des Stockwerks (begehbar, aber nicht barrierefrei)
///
/// Ein Farbkanal gilt als "dunkel", wenn sein Wert (0–255) unter dieser Grenze liegt.
/// 128 statt 1, damit auch leicht verfärbte Pixel (z. B. JPEG-Artefakte) zählen.
pub const WALKABLE_THRESHOLD: u8 = 128;

// ---------------------------------------------------------------------------
// Datentypen: Gebäude-Infos (kommen aus der JSON)
// ---------------------------------------------------------------------------

/// Ein Stockwerk, so wie es in der JSON steht.
///
/// Die Parser-Felder (`mask`, `rooms`, `stairs`, `elevators`) werden aus der JSON
/// gelesen, aber beim Serialisieren weggelassen. So landen sie nicht in den
/// Antworten der API ans Frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorInfo {
    // Parser + Frontend
    /// Gezählt in halben Stockwerken:
    /// gerade = ganze Stockwerke (-2 = UG1, 0 = EG, 2 = OG1, ...),
    /// ungerade = Zwischenetagen (-1 = UG1 Z, 1 = EG Z, 3 = OG1 Z, ...).
    pub floor: i8,

    // Frontend
    pub label: String,
    pub map: String,

    // Stehen nicht in der JSON – werden in `parse_floor` aus der Maske gesetzt.
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,

    // Parser (nur lesen, nicht an Clients schicken)
    #[serde(skip_serializing)]
    pub mask: String,
    #[serde(default, skip_serializing)]
    pub rooms: HashMap<String, Vec<(u32, u32)>>,
    #[serde(default, skip_serializing)]
    pub stairs: HashMap<String, (u32, u32)>,
    #[serde(default, skip_serializing)]
    pub elevators: HashMap<String, (u32, u32)>,
}

/// Das ganze Gebäude: ID, Name + alle Stockwerke.
///
/// `subtitle` und `default_start` sind normale Strings:
/// Fehlen sie in der JSON, setzt serde sie auf "" (leerer String).
/// So kann die UI den Untertitel direkt anzeigen, ohne `None` prüfen zu müssen.
///
/// `thumbnail` und `cover` sind optional:
/// Fehlen sie in der JSON, setzt serde sie auf `None`.
///
/// So funktionieren alte JSON-Dateien ohne diese Felder weiter.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BuildingInfo {
    pub id: String,
    pub building: String,
    pub floors: Vec<FloorInfo>,

    /// Untertitel, z. B. "Institut für Informatik"
    #[serde(default)]
    pub subtitle: String,
    /// Kleines Vorschaubild für die Gebäudeliste
    #[serde(default)]
    pub thumbnail: Option<String>,
    /// Großes Titelbild des Gebäudes
    #[serde(default)]
    pub cover: Option<String>,
    /// Raum, in dem die Suche standardmäßig startet (z. B. der Eingang)
    #[serde(default)]
    pub default_start: String,
}

// ---------------------------------------------------------------------------
// Datentypen: Graph (Ergebnis des Parsers, Eingabe für die Engine)
// ---------------------------------------------------------------------------

/// Index eines Knotens in `BuildingGraph::nodes`.
pub type NodeId = usize;

/// Barrierefrei (BF) oder nicht barrierefrei (NBF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeKind {
    BF,
    NBF,
}

/// Gerichtete Kante zu einem anderen Knoten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub to: NodeId,
    /// In Pixeln: 15 (gerade), 22 (diagonal), 125/250 (Aufzug), 150/300 (Treppe)
    pub weight: u32,
    pub kind: EdgeKind,
}

/// Ein begehbarer Punkt auf einem Stockwerk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub x: u32,
    pub y: u32,
    /// Halbe Stockwerke wie in `FloorInfo::floor` (gerade = ganz, ungerade = Zwischenetage).
    pub floor: i8,
    pub edges: Vec<Edge>,
}

/// Der fertige Graph: alle Knoten + welche Knoten zu welchem Raum gehören.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingGraph {
    pub nodes: Vec<Node>,
    pub rooms: HashMap<String, Vec<NodeId>>,
}

// ---------------------------------------------------------------------------
// Funktionen
// ---------------------------------------------------------------------------

/// Einstiegspunkt: baut aus einer Gebäude-JSON den kompletten Graphen.
/// Akzeptiert beliebige Pfad-Typen (`&str`, `String`, `&Path`, `PathBuf`).
pub fn build_graph(
    json_path: impl AsRef<Path>,
) -> Result<(BuildingGraph, BuildingInfo), Box<dyn Error>> {
    let mut info = load_json(json_path)?;

    let mut nodes: Vec<Node> = Vec::new();
    for floor_info in info.floors.iter_mut() {
        parse_floor(floor_info, &mut nodes)?;
    }

    // Treppen = nicht barrierefrei, Aufzüge = barrierefrei
    connect_floors(
        &info.floors,
        &mut nodes,
        EdgeKind::NBF,
        STAIRS_WEIGHT_PER_HALF_FLOOR,
    );
    connect_floors(
        &info.floors,
        &mut nodes,
        EdgeKind::BF,
        ELEVATOR_WEIGHT_PER_HALF_FLOOR,
    );

    let rooms = map_rooms(&info.floors, &nodes);

    Ok((BuildingGraph { nodes, rooms }, info))
}

/// Liest die JSON-Datei und wandelt sie mit serde in ein `BuildingInfo` um.
fn load_json(json_path: impl AsRef<Path>) -> Result<BuildingInfo, Box<dyn Error>> {
    let text = fs::read_to_string(json_path)?;
    let info: BuildingInfo = serde_json::from_str(&text)?;
    Ok(info)
}

/// Rastert die Maske eines Stockwerks und hängt die Knoten an `nodes` an.
///
/// * Die Maske wird in Zellen von STEP_SIZE × STEP_SIZE Pixeln aufgeteilt.
/// * Enthält eine Zelle mindestens einen begehbaren (schwarzen) Pixel, bekommt sie
///   einen Knoten, und zwar auf dem begehbaren Pixel, der der Zellmitte am nächsten ist.
///   (Würde man nur einen festen Pixel pro Zelle prüfen, würden dünne Gänge
///   übersehen und der Graph in viele Teile zerfallen.)
/// * Jeder Knoten wird mit seinen bis zu 8 Nachbarzellen verbunden (gerade + diagonal),
///   aber nur, wenn die Verbindungslinie komplett begehbar ist
///   (sonst würde man durch Wände "springen").
/// * Geht die Linie über einen roten Pixel (Treppe im selben Stockwerk),
///   wird die Kante `NBF`, sonst `BF`.
/// * Liegt einer der beiden Knoten an der Wand (`WALL_DISTANCE`), bekommt die
///   Kante `WALL_PENALTY` dazu. So führt A* die Route durch die Mitte der Gänge.
/// * Setzt nebenbei `width` und `height` des Stockwerks aus der Maskengröße.
fn parse_floor(floor_info: &mut FloorInfo, nodes: &mut Vec<Node>) -> Result<(), Box<dyn Error>> {
    let mask = image::open(&floor_info.mask)?.to_rgb8();
    let (width, height) = mask.dimensions();
    floor_info.width = width;
    floor_info.height = height;

    // Schwarz = Laufweg
    let is_path = |x: u32, y: u32| {
        let [r, g, b] = mask.get_pixel(x, y).0;
        r < WALKABLE_THRESHOLD && g < WALKABLE_THRESHOLD && b < WALKABLE_THRESHOLD
    };
    // Rot = Treppe innerhalb des Stockwerks
    let is_stairs = |x: u32, y: u32| {
        let [r, g, b] = mask.get_pixel(x, y).0;
        r >= WALKABLE_THRESHOLD && g < WALKABLE_THRESHOLD && b < WALKABLE_THRESHOLD
    };
    let is_walkable = |x: u32, y: u32| is_path(x, y) || is_stairs(x, y);

    // Liegt in einem Quadrat um (x, y) ein nicht begehbarer Pixel?
    // Der Bildrand zählt auch als Wand.
    let near_wall = |x: u32, y: u32| {
        if x < WALL_DISTANCE
            || y < WALL_DISTANCE
            || x + WALL_DISTANCE >= width
            || y + WALL_DISTANCE >= height
        {
            return true;
        }
        for ny in y - WALL_DISTANCE..=y + WALL_DISTANCE {
            for nx in x - WALL_DISTANCE..=x + WALL_DISTANCE {
                if !is_walkable(nx, ny) {
                    return true;
                }
            }
        }
        false
    };

    // Prüft STEP_SIZE + 1 Punkte auf der Linie von a nach b (inkl. Start und Ende).
    // None = Linie geht durch eine Wand, sonst BF oder NBF (wenn eine Treppe dabei ist).
    let line_kind = |(ax, ay): (u32, u32), (bx, by): (u32, u32)| {
        let steps = STEP_SIZE as i64;
        let mut kind = EdgeKind::BF;
        for i in 0..=steps {
            let x = (ax as i64 + (bx as i64 - ax as i64) * i / steps) as u32;
            let y = (ay as i64 + (by as i64 - ay as i64) * i / steps) as u32;
            if !is_walkable(x, y) {
                return None;
            }
            if is_stairs(x, y) {
                kind = EdgeKind::NBF;
            }
        }
        Some(kind)
    };

    // Anzahl Zellen (die letzte Zelle am Rand darf kleiner sein)
    let cols = width.div_ceil(STEP_SIZE);
    let rows = height.div_ceil(STEP_SIZE);

    // grid[row * cols + col] = NodeId, falls die Zelle einen Knoten hat
    let mut grid: Vec<Option<NodeId>> = vec![None; (cols * rows) as usize];

    // Die Knoten dieses Stockwerks beginnen ab hier in `nodes`
    let first_id = nodes.len();

    // 1) Knoten anlegen: pro Zelle den begehbaren Pixel nahe der Mitte suchen
    for row in 0..rows {
        for col in 0..cols {
            let (x0, y0) = (col * STEP_SIZE, row * STEP_SIZE);
            let (x1, y1) = ((x0 + STEP_SIZE).min(width), (y0 + STEP_SIZE).min(height));
            let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2); // Zellmitte

            let mut best: Option<(u32, u32, u32)> = None; // (Abstand², x, y)
            for y in y0..y1 {
                for x in x0..x1 {
                    if is_walkable(x, y) {
                        let d = x.abs_diff(cx).pow(2) + y.abs_diff(cy).pow(2);
                        if best.is_none_or(|(bd, _, _)| d < bd) {
                            best = Some((d, x, y));
                        }
                    }
                }
            }

            if let Some((_, x, y)) = best {
                let id = nodes.len();
                nodes.push(Node {
                    id,
                    x,
                    y,
                    floor: floor_info.floor,
                    edges: Vec::new(),
                });
                grid[(row * cols + col) as usize] = Some(id);
            }
        }
    }

    // Für jeden neuen Knoten einmal merken, ob er an der Wand liegt.
    // Index = NodeId - first_id
    let at_wall: Vec<bool> = nodes[first_id..]
        .iter()
        .map(|n| near_wall(n.x, n.y))
        .collect();

    // 2) Kanten anlegen (8 Richtungen).
    // Wir prüfen nur 4 "Vorwärts"-Richtungen und tragen die Kante in beide Knoten ein –
    // so wird jedes Paar genau einmal betrachtet.
    const DIRECTIONS: [(i64, i64, u32); 4] = [
        (1, 0, WEIGHT_STRAIGHT),  // rechts
        (0, 1, WEIGHT_STRAIGHT),  // unten
        (1, 1, WEIGHT_DIAGONAL),  // unten rechts
        (-1, 1, WEIGHT_DIAGONAL), // unten links
    ];

    for row in 0..rows {
        for col in 0..cols {
            let Some(a) = grid[(row * cols + col) as usize] else {
                continue;
            };

            for (dc, dr, weight) in DIRECTIONS {
                let (nc, nr) = (col as i64 + dc, row as i64 + dr);
                if nc < 0 || nc >= cols as i64 || nr >= rows as i64 {
                    continue;
                }
                let Some(b) = grid[(nr as u32 * cols + nc as u32) as usize] else {
                    continue;
                };

                let Some(kind) = line_kind((nodes[a].x, nodes[a].y), (nodes[b].x, nodes[b].y))
                else {
                    continue;
                };

                // Kante an der Wand → etwas teurer
                let weight = if at_wall[a - first_id] || at_wall[b - first_id] {
                    weight + WALL_PENALTY
                } else {
                    weight
                };

                nodes[a].edges.push(Edge {
                    to: b,
                    weight,
                    kind,
                });
                nodes[b].edges.push(Edge {
                    to: a,
                    weight,
                    kind,
                });
            }
        }
    }

    Ok(())
}

/// Ordnet jedem Raumnamen die Knoten zu, die seinen Türen am nächsten liegen.
/// Ein Raum mit mehreren Türen bekommt mehrere Knoten (doppelte werden entfernt).
fn map_rooms(floors: &[FloorInfo], nodes: &[Node]) -> HashMap<String, Vec<NodeId>> {
    let mut rooms: HashMap<String, Vec<NodeId>> = HashMap::new();

    for floor in floors {
        for (name, doors) in &floor.rooms {
            for &door in doors {
                match find_closest_node(nodes, floor.floor, door) {
                    Some(id) => {
                        let entry = rooms.entry(name.clone()).or_default();
                        if !entry.contains(&id) {
                            entry.push(id);
                        }
                    }
                    None => eprintln!(
                        "Warnung: Tür {:?} von Raum {} (Stockwerk {}) hat keinen Knoten",
                        door, name, floor.floor
                    ),
                }
            }
        }
    }

    rooms
}

/// Verbindet Stockwerke über gleichnamige Treppen (`EdgeKind::NBF`)
/// bzw. Aufzüge (`EdgeKind::BF`), z. B. "T1" auf UG1 mit "T1" auf UG1 Z.
///
/// `floor` zählt halbe Stockwerke (UG1 = -2, UG1 Z = -1, EG = 0, EG Z = 1, ...).
/// Jede Treppe/jeder Aufzug wird mit dem nächsthöheren Stockwerk verbunden, auf dem
/// es sie/ihn auch gibt. Hält ein Aufzug z. B. nicht auf der Zwischenetage, geht
/// die Kante direkt von EG nach OG1.
/// Gewicht = `weight_per_half_floor` · Anzahl halber Stockwerke dazwischen
///          + waagrechter Abstand der beiden Knoten in Pixeln (aufgerundet)
/// → Treppe 150/300, Aufzug 125/250 pro halbem/ganzem Stockwerk, plus der Weg,
///   den man dabei auf der Karte zurücklegt (Treppen liegen oben und unten
///   nicht immer an exakt derselben Stelle). So bleibt A* genau.
fn connect_floors(
    floors: &[FloorInfo],
    nodes: &mut [Node],
    kind: EdgeKind,
    weight_per_half_floor: u32,
) {
    // Stockwerke von unten nach oben sortieren
    let mut sorted: Vec<&FloorInfo> = floors.iter().collect();
    sorted.sort_by_key(|f| f.floor);

    for (i, lower) in sorted.iter().enumerate() {
        for (name, &pos_lower) in points_of(lower, kind) {
            // Nächsthöheres Stockwerk suchen, auf dem es diese Treppe/diesen Aufzug gibt
            let Some((upper, pos_upper)) = sorted[i + 1..]
                .iter()
                .find_map(|u| points_of(u, kind).get(name).map(|&p| (*u, p)))
            else {
                continue;
            };

            let a = find_closest_node(nodes, lower.floor, pos_lower);
            let b = find_closest_node(nodes, upper.floor, pos_upper);
            let (Some(a), Some(b)) = (a, b) else { continue };

            let half_floors_apart = (upper.floor as i16 - lower.floor as i16).unsigned_abs() as u32;
            let weight = weight_per_half_floor * half_floors_apart
                + horizontal_distance(&nodes[a], &nodes[b]);

            nodes[a].edges.push(Edge {
                to: b,
                weight,
                kind,
            });
            nodes[b].edges.push(Edge {
                to: a,
                weight,
                kind,
            });
        }
    }
}

/// Waagrechter Abstand zweier Knoten in Pixeln, aufgerundet.
/// (Das Stockwerk spielt keine Rolle, nur x und y.)
fn horizontal_distance(a: &Node, b: &Node) -> u32 {
    let dx = a.x.abs_diff(b.x) as f64;
    let dy = a.y.abs_diff(b.y) as f64;
    (dx * dx + dy * dy).sqrt().ceil() as u32
}

/// Treppen (`NBF`) bzw. Aufzüge (`BF`) eines Stockwerks.
fn points_of(floor: &FloorInfo, kind: EdgeKind) -> &HashMap<String, (u32, u32)> {
    match kind {
        EdgeKind::NBF => &floor.stairs,
        EdgeKind::BF => &floor.elevators,
    }
}

/// Sucht den Knoten auf `floor`, der am nächsten an (x, y) liegt.
/// Gibt `None` zurück, wenn das Stockwerk keine Knoten hat.
fn find_closest_node(nodes: &[Node], floor: i8, (x, y): (u32, u32)) -> Option<NodeId> {
    nodes
        .iter()
        .filter(|n| n.floor == floor)
        .min_by_key(|n| {
            let dx = n.x as i64 - x as i64;
            let dy = n.y as i64 - y as i64;
            dx * dx + dy * dy // Wurzel unnötig: Vergleich funktioniert auch quadriert
        })
        .map(|n| n.id)
}

// ---------------------------------------------------------------------------
// Tests  (`cargo test -p parser`)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GrayImage, Luma, Rgb, RgbImage};
    use std::path::{Path, PathBuf};

    /// Legt eine Test-Maske an: weißer Hintergrund, schwarzer Gang
    /// über die ganze Breite (x = 0..=150) zwischen y_from und y_to.
    fn write_corridor_mask(name: &str, y_from: u32, y_to: u32) -> PathBuf {
        let path = std::env::temp_dir().join(format!("campuspath_{name}.png"));
        let img = GrayImage::from_fn(151, 91, |_x, y| {
            if (y_from..=y_to).contains(&y) {
                Luma([0])
            } else {
                Luma([255])
            }
        });
        img.save(&path).unwrap();
        path
    }

    fn floor(floor: i8, mask: &Path) -> FloorInfo {
        FloorInfo {
            floor,
            label: format!("F{floor}"),
            map: String::new(),
            width: 0,
            height: 0,
            mask: mask.to_string_lossy().into_owned(),
            rooms: HashMap::from([("R1".to_string(), vec![(0, 0)])]),
            stairs: HashMap::from([("T1".to_string(), (150, 37))]),
            elevators: HashMap::from([("E1".to_string(), (0, 37))]),
        }
    }

    /// Schreibt ein `BuildingInfo` als JSON, wie es in `data/buildings/` liegt.
    /// (`serde_json::to_string` geht nicht, weil es die Parser-Felder weglässt.)
    fn building_json(info: &BuildingInfo) -> String {
        let floors: Vec<_> = info
            .floors
            .iter()
            .map(|f| {
                serde_json::json!({
                    "floor": f.floor,
                    "label": f.label,
                    "map": f.map,
                    "mask": f.mask,
                    "rooms": f.rooms,
                    "stairs": f.stairs,
                    "elevators": f.elevators,
                })
            })
            .collect();
        serde_json::json!({ "id": info.id, "building": info.building, "floors": floors })
            .to_string()
    }

    #[test]
    fn parse_floor_creates_grid_and_edges() {
        let mask = write_corridor_mask("grid", 25, 50);
        let mut f = floor(0, &mask);
        let mut nodes = Vec::new();
        parse_floor(&mut f, &mut nodes).unwrap();

        assert_eq!((f.width, f.height), (151, 91));
        // 11 Zellen in x-Richtung · 3 Zellzeilen (y 15–29, 30–44, 45–59)
        assert_eq!(nodes.len(), 33);
        assert!(nodes.iter().all(|n| (25..=50).contains(&n.y)));

        // Knoten in der Mitte (Zellmitte 82/37 ist begehbar) hat 8 Nachbarn
        let mid = nodes.iter().find(|n| n.x == 82 && n.y == 37).unwrap();
        assert_eq!(mid.edges.len(), 8);
        assert!(mid.edges.iter().all(|e| e.kind == EdgeKind::BF));

        // Die Nachbarn oben (y = 25) und unten (y = 50) liegen an der Wand:
        // nur links und rechts (y = 37) bleibt das Gewicht ohne Strafe.
        let count = |w: u32| mid.edges.iter().filter(|e| e.weight == w).count();
        assert_eq!(count(WEIGHT_STRAIGHT), 2); // links, rechts
        assert_eq!(count(WEIGHT_STRAIGHT + WALL_PENALTY), 2); // oben, unten
        assert_eq!(count(WEIGHT_DIAGONAL + WALL_PENALTY), 4); // diagonal
    }

    #[test]
    fn edges_at_wall_cost_more_than_in_the_middle() {
        // Gang von y = 25 bis 50: Knoten liegen auf y = 25 (Wand), 37 (Mitte), 50 (Wand)
        let mask = write_corridor_mask("wall", 25, 50);
        let mut f = floor(0, &mask);
        let mut nodes = Vec::new();
        parse_floor(&mut f, &mut nodes).unwrap();

        // Gewicht der Kante nach rechts für einen Knoten bei (x, y)
        let right_edge = |x: u32, y: u32| {
            let n = nodes.iter().find(|n| n.x == x && n.y == y).unwrap();
            n.edges
                .iter()
                .find(|e| nodes[e.to].x == x + STEP_SIZE && nodes[e.to].y == y)
                .unwrap()
                .weight
        };

        // In der Mitte: normales Gewicht, an der Wand: mit Strafe
        assert_eq!(right_edge(67, 37), WEIGHT_STRAIGHT);
        assert_eq!(right_edge(67, 25), WEIGHT_STRAIGHT + WALL_PENALTY);
        assert_eq!(right_edge(67, 50), WEIGHT_STRAIGHT + WALL_PENALTY);
    }

    #[test]
    fn red_stairs_on_same_floor_are_not_barrier_free() {
        // Schwarzer Gang (y = 25..=50) mit einer roten Treppe bei x = 70..=80
        let path = std::env::temp_dir().join("campuspath_red_stairs.png");
        RgbImage::from_fn(151, 91, |x, y| {
            if !(25..=50).contains(&y) {
                Rgb([255, 255, 255])
            } else if (70..=80).contains(&x) {
                Rgb([255, 0, 0])
            } else {
                Rgb([0, 0, 0])
            }
        })
        .save(&path)
        .unwrap();

        let mut f = floor(2, &path);
        let mut nodes = Vec::new();
        parse_floor(&mut f, &mut nodes).unwrap();

        // Die Treppe ist begehbar: der Gang zerfällt nicht in zwei Teile
        assert_eq!(nodes.len(), 33);

        for n in &nodes {
            for e in &n.edges {
                let (x1, x2) = (n.x.min(nodes[e.to].x), n.x.max(nodes[e.to].x));
                // Kanten über die Treppe sind NBF, alle anderen BF
                let crosses_stairs = x1 <= 80 && x2 >= 70;
                let expected = if crosses_stairs {
                    EdgeKind::NBF
                } else {
                    EdgeKind::BF
                };
                assert_eq!(e.kind, expected, "Kante ({x1}) -> ({x2})");
            }
        }
        assert!(
            nodes
                .iter()
                .flat_map(|n| &n.edges)
                .any(|e| e.kind == EdgeKind::NBF)
        );
    }

    #[test]
    fn thin_corridor_is_found_and_connected() {
        // Nur 3 px breit (y = 40..=42) – liegt zwischen den Rasterzeilen 30 und 45
        let mask = write_corridor_mask("thin", 40, 42);
        let mut f = floor(0, &mask);
        let mut nodes = Vec::new();
        parse_floor(&mut f, &mut nodes).unwrap();

        assert_eq!(nodes.len(), 11);
        // Kette: die beiden Enden haben 1 Nachbarn, alle anderen 2
        let degrees: Vec<usize> = nodes.iter().map(|n| n.edges.len()).collect();
        assert_eq!(degrees.iter().filter(|&&d| d == 1).count(), 2);
        assert_eq!(degrees.iter().filter(|&&d| d == 2).count(), 9);
    }

    #[test]
    fn build_graph_end_to_end() {
        let mask = write_corridor_mask("e2e", 25, 50);
        let info = BuildingInfo {
            id: "id".into(),
            building: "Test".into(),
            floors: vec![floor(-2, &mask), floor(0, &mask)],
            ..Default::default()
        };
        let json_path = std::env::temp_dir().join("campuspath_e2e.json");
        fs::write(&json_path, building_json(&info)).unwrap();

        let (graph, info) = build_graph(json_path.to_str().unwrap()).unwrap();
        assert_eq!(info.floors[0].width, 151);

        // Tür (0,0) liegt im weißen Bereich → wird auf den nächsten Gangknoten (7,25) gesnappt,
        // einmal auf UG1 (-2) und einmal auf EG (0)
        let r1 = &graph.rooms["R1"];
        assert_eq!(r1.len(), 2);
        assert!(
            r1.iter()
                .all(|&id| graph.nodes[id].x == 7 && graph.nodes[id].y == 25)
        );

        // UG1 → EG ist ein ganzes Stockwerk: Treppe 300 (NBF), Aufzug 250 (BF)
        let all_edges: Vec<&Edge> = graph.nodes.iter().flat_map(|n| &n.edges).collect();
        let stairs: Vec<_> = all_edges
            .iter()
            .filter(|e| e.kind == EdgeKind::NBF)
            .collect();
        assert_eq!(stairs.len(), 2);
        assert!(stairs.iter().all(|e| e.weight == 300));
        let lifts = all_edges
            .iter()
            .filter(|e| e.kind == EdgeKind::BF && e.weight == 250)
            .count();
        assert_eq!(lifts, 2);
    }

    #[test]
    fn half_floors_are_connected() {
        // EG (0), EG Z (1), OG1 (2). Die Treppe T1 gibt es überall,
        // der Aufzug E1 hält nicht auf der Zwischenetage.
        let mask = write_corridor_mask("half", 25, 50);
        let mut eg_z = floor(1, &mask);
        eg_z.elevators.clear();
        let info = BuildingInfo {
            id: "id".into(),
            building: "Test".into(),
            floors: vec![floor(0, &mask), eg_z, floor(2, &mask)],
            ..Default::default()
        };
        let json_path = std::env::temp_dir().join("campuspath_half.json");
        fs::write(&json_path, building_json(&info)).unwrap();

        let (graph, _) = build_graph(json_path.to_str().unwrap()).unwrap();

        // Treppe: EG → EG Z und EG Z → OG1, je ein halbes Stockwerk = 150 (hin + zurück)
        let stairs: Vec<&Edge> = graph
            .nodes
            .iter()
            .flat_map(|n| &n.edges)
            .filter(|e| e.kind == EdgeKind::NBF)
            .collect();
        assert_eq!(stairs.len(), 4);
        assert!(
            stairs
                .iter()
                .all(|e| e.weight == STAIRS_WEIGHT_PER_HALF_FLOOR)
        );

        // Aufzug: direkt EG → OG1, ein ganzes Stockwerk = 250 (hin + zurück)
        let nodes = &graph.nodes;
        let lifts: Vec<(i8, i8)> = nodes
            .iter()
            .flat_map(|n| {
                n.edges
                    .iter()
                    .filter(|e| e.kind == EdgeKind::BF && e.weight == 250)
                    .map(move |e| (n.floor, nodes[e.to].floor))
            })
            .collect();
        assert_eq!(lifts.len(), 2);
        assert!(lifts.contains(&(0, 2)) && lifts.contains(&(2, 0)));
    }

    /// Baut einen Graphen aus zwei Stockwerken: EG (0) und OG1 (2), beide mit dem
    /// Gang-Test-Bild. `change_og1` kann OG1 vorher anpassen.
    fn two_floor_graph(name: &str, change_og1: impl FnOnce(&mut FloorInfo)) -> BuildingGraph {
        let mask = write_corridor_mask(name, 25, 50);
        let mut og1 = floor(2, &mask);
        change_og1(&mut og1);
        let info = BuildingInfo {
            id: "id".into(),
            building: "Test".into(),
            floors: vec![floor(0, &mask), og1],
            ..Default::default()
        };
        let json_path = std::env::temp_dir().join(format!("campuspath_{name}.json"));
        fs::write(&json_path, building_json(&info)).unwrap();
        build_graph(&json_path).unwrap().0
    }

    /// Alle Kanten, die zwischen zwei verschiedenen Stockwerken liegen.
    fn floor_edges(graph: &BuildingGraph) -> Vec<(&Node, &Edge)> {
        graph
            .nodes
            .iter()
            .flat_map(|n| n.edges.iter().map(move |e| (n, e)))
            .filter(|(n, e)| graph.nodes[e.to].floor != n.floor)
            .collect()
    }

    #[test]
    fn stairs_are_nbf_and_elevators_are_bf() {
        // Treppe T1 bei (150, 37), Aufzug E1 bei (0, 37) – auf beiden Stockwerken
        let graph = two_floor_graph("kinds", |_| {});
        let edges = floor_edges(&graph);

        // je 1 Treppe und 1 Aufzug, jeweils hin + zurück
        assert_eq!(edges.len(), 4);
        for (n, e) in edges {
            if n.x == 150 {
                assert_eq!(e.kind, EdgeKind::NBF, "Treppe muss NBF sein");
            } else {
                assert_eq!(e.kind, EdgeKind::BF, "Aufzug muss BF sein");
            }
        }
    }

    #[test]
    fn vertical_weight_adds_horizontal_distance() {
        // Auf OG1 liegt die Treppe 68 px weiter links als im EG
        // (82 ist genau ein Rasterknoten, also wird nichts verschoben)
        let graph = two_floor_graph("weights", |og1| {
            og1.stairs.insert("T1".into(), (82, 37));
        });

        for (n, e) in floor_edges(&graph) {
            let other = &graph.nodes[e.to];
            let dist = horizontal_distance(n, other);
            if e.kind == EdgeKind::NBF {
                // EG (150, 37) -> OG1 (82, 37): ganzes Stockwerk + 68 px
                assert_eq!(dist, 68);
                assert_eq!(e.weight, 2 * STAIRS_WEIGHT_PER_HALF_FLOOR + 68);
            } else {
                // Aufzug liegt oben und unten gleich: nur das Stockwerk zählt
                assert_eq!(dist, 0);
                assert_eq!(e.weight, 2 * ELEVATOR_WEIGHT_PER_HALF_FLOOR);
            }
        }
    }

    #[test]
    fn room_on_two_floors_keeps_doors_from_both() {
        // R1 hat im EG eine Tür bei (0, 0) und in OG1 eine bei (150, 90)
        let graph = two_floor_graph("rooms", |og1| {
            og1.rooms.insert("R1".into(), vec![(150, 90)]);
        });

        let doors = &graph.rooms["R1"];
        assert_eq!(doors.len(), 2, "Türen von beiden Stockwerken behalten");
        let mut floors: Vec<i8> = doors.iter().map(|&id| graph.nodes[id].floor).collect();
        floors.sort();
        assert_eq!(floors, vec![0, 2]);
    }

    #[test]
    fn parser_fields_are_not_serialized() {
        let mask = write_corridor_mask("serialize", 25, 50);
        let json = serde_json::to_value(floor(0, &mask)).unwrap();

        // Frontend-Felder sind drin ...
        for key in ["floor", "label", "map", "width", "height"] {
            assert!(json.get(key).is_some(), "{key} fehlt");
        }
        // ... Parser-Felder nicht
        for key in ["mask", "rooms", "stairs", "elevators"] {
            assert!(json.get(key).is_none(), "{key} sollte nicht drin sein");
        }
    }

    #[test]
    fn optional_building_fields() {
        // Alte JSON ohne die neuen Felder:
        // subtitle und default_start sind leere Strings, thumbnail und cover sind None
        let old = r#"{ "id": "x", "building": "Alt", "floors": [] }"#;
        let info: BuildingInfo = serde_json::from_str(old).unwrap();
        assert_eq!(info.subtitle, "");
        assert_eq!(info.default_start, "");
        assert_eq!(info.thumbnail, None);
        assert_eq!(info.cover, None);

        // Neue JSON mit den Feldern: werden eingelesen
        let new = r#"{ "id": "x", "building": "Neu", "floors": [],
                       "subtitle": "Untertitel", "thumbnail": "/t.webp",
                       "cover": "/i.webp", "default_start": "U101" }"#;
        let info: BuildingInfo = serde_json::from_str(new).unwrap();
        assert_eq!(info.subtitle, "Untertitel");
        assert_eq!(info.thumbnail.as_deref(), Some("/t.webp"));
        assert_eq!(info.cover.as_deref(), Some("/i.webp"));
        assert_eq!(info.default_start, "U101");
    }

    #[test]
    fn closest_node_respects_floor() {
        let nodes = vec![
            Node {
                id: 0,
                x: 0,
                y: 0,
                floor: 0,
                edges: vec![],
            },
            Node {
                id: 1,
                x: 100,
                y: 100,
                floor: -1,
                edges: vec![],
            },
        ];
        assert_eq!(find_closest_node(&nodes, -1, (0, 0)), Some(1));
        assert_eq!(find_closest_node(&nodes, 5, (0, 0)), None);
    }
}
