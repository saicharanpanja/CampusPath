//! Debug-Bild für den Parser.
//!
//! Baut den Graphen aus einer Gebäude-JSON und malt für jedes Stockwerk ein PNG
//! auf die (aufgehellte) Maske:
//! * graue Linien = Kanten (BF), orange Linien = Kanten über eine Treppe im Stockwerk (NBF)
//! * grüne Punkte = erreichbare Knoten, rote Punkte = nicht erreichbare Knoten
//! * blaue Quadrate = Türen (Knoten, auf die eine Raumtür gesnappt wurde)
//! * lila Quadrate = Treppen, türkise Quadrate = Aufzüge
//!
//! Aufruf im Hauptordner des Projekts:
//!   cargo run -p parser --example debug_graph
//!   cargo run -p parser --example debug_graph -- data/json/oett67.json U101
//!   cargo run -p parser --example debug_graph -- data/json/oett67.json U101 bf
//!
//! 1. Argument: Pfad zur JSON (Standard: DEFAULT_JSON)
//! 2. Argument: Startraum für die Erreichbarkeitsprüfung (Standard: default_start aus der JSON)
//! 3. Argument: `bf` = nur barrierefreie Wege prüfen (ohne Treppen)
//!
//! Die Bilder landen im Ordner `debug/`, z. B. `debug/oett67_floor_-2.png`.

use std::collections::HashSet;
use std::error::Error;
use std::fs;

use image::{Rgb, RgbImage};
use parser::{EdgeKind, Node, build_graph, check_reachability};

/// Diese JSON wird genommen, wenn kein Pfad angegeben ist.
const DEFAULT_JSON: &str = "data/json/oett67.json";
/// Ordner für die fertigen Bilder.
const OUT_DIR: &str = "debug";

// Farben
const EDGE_BF: Rgb<u8> = Rgb([160, 160, 160]);
const EDGE_NBF: Rgb<u8> = Rgb([255, 140, 0]);
const NODE_REACHABLE: Rgb<u8> = Rgb([0, 170, 0]);
const NODE_UNREACHABLE: Rgb<u8> = Rgb([220, 0, 0]);
const DOOR: Rgb<u8> = Rgb([0, 90, 255]);
const STAIRS: Rgb<u8> = Rgb([200, 0, 200]);
const ELEVATOR: Rgb<u8> = Rgb([0, 180, 200]);

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let json_path = args.next().unwrap_or_else(|| DEFAULT_JSON.to_string());
    let start_arg = args.next().filter(|s| !s.is_empty());
    let barrier_free = args.next().as_deref() == Some("bf");

    let (graph, info) = build_graph(&json_path)?;
    println!(
        "{}: {} Knoten, {} Räume",
        info.building,
        graph.nodes.len(),
        graph.rooms.len()
    );

    // Erreichbarkeit prüfen (nur wenn es einen Startraum gibt)
    let start_room = start_arg.unwrap_or_else(|| info.default_start.clone());
    let report = if start_room.is_empty() {
        println!("Kein Startraum (default_start ist leer), Erreichbarkeit wird nicht geprüft.");
        None
    } else {
        match check_reachability(&graph, &start_room, barrier_free) {
            Ok(report) => {
                if barrier_free {
                    println!("Nur barrierefreie Wege (ohne Treppen).");
                }
                if report.all_rooms_reachable() {
                    println!("Alle Räume sind von {start_room} aus erreichbar.");
                } else {
                    println!(
                        "Nicht erreichbar von {start_room} aus: {}",
                        report.unreachable_rooms.join(", ")
                    );
                }
                Some(report)
            }
            Err(e) => {
                println!("Warnung: {e}, Erreichbarkeit wird nicht geprüft.");
                None
            }
        }
    };

    // Alle Knoten, auf die eine Raumtür gesnappt wurde
    let door_nodes: HashSet<usize> = graph.rooms.values().flatten().copied().collect();

    fs::create_dir_all(OUT_DIR)?;

    for floor in &info.floors {
        // Maske aufhellen, damit die Markierungen gut zu sehen sind
        let mask = image::open(&floor.mask)?.to_rgb8();
        let mut img = RgbImage::from_fn(mask.width(), mask.height(), |x, y| {
            let Rgb([r, g, b]) = *mask.get_pixel(x, y);
            Rgb([lighten(r), lighten(g), lighten(b)])
        });

        let nodes: Vec<&Node> = graph
            .nodes
            .iter()
            .filter(|n| n.floor == floor.floor)
            .collect();

        // 1) Kanten innerhalb des Stockwerks (jedes Paar nur einmal)
        for n in &nodes {
            for e in &n.edges {
                let other = &graph.nodes[e.to];
                if other.floor != floor.floor || e.to < n.id {
                    continue;
                }
                let color = if e.kind == EdgeKind::NBF {
                    EDGE_NBF
                } else {
                    EDGE_BF
                };
                draw_line(&mut img, (n.x, n.y), (other.x, other.y), color);
            }
        }

        // 2) Türen
        for n in nodes.iter().filter(|n| door_nodes.contains(&n.id)) {
            draw_square(&mut img, n.x, n.y, 3, DOOR);
        }

        // 3) Treppen und Aufzüge (Koordinaten aus der JSON)
        for &(x, y) in floor.stairs.values() {
            draw_square(&mut img, x, y, 4, STAIRS);
        }
        for &(x, y) in floor.elevators.values() {
            draw_square(&mut img, x, y, 4, ELEVATOR);
        }

        // 4) Knoten: grün = erreichbar, rot = nicht erreichbar
        let mut unreachable = 0;
        for n in &nodes {
            let ok = report.as_ref().is_none_or(|r| r.reachable[n.id]);
            if !ok {
                unreachable += 1;
            }
            let color = if ok { NODE_REACHABLE } else { NODE_UNREACHABLE };
            draw_square(&mut img, n.x, n.y, 1, color);
        }

        let path = format!("{OUT_DIR}/{}_floor_{}.png", info.id, floor.floor);
        img.save(&path)?;
        println!(
            "{} ({}): {} Knoten, davon {} nicht erreichbar -> {path}",
            floor.label,
            floor.floor,
            nodes.len(),
            unreachable
        );
    }

    Ok(())
}

/// Macht einen Farbwert heller: Schwarz (0) wird hellgrau (170), Weiß bleibt Weiß.
fn lighten(v: u8) -> u8 {
    255 - (255 - v) / 3
}

/// Malt ein gefülltes Quadrat mit "Radius" r um (x, y). Pixel außerhalb des Bildes
/// werden ignoriert.
fn draw_square(img: &mut RgbImage, x: u32, y: u32, r: u32, color: Rgb<u8>) {
    for py in y.saturating_sub(r)..=y + r {
        for px in x.saturating_sub(r)..=x + r {
            if px < img.width() && py < img.height() {
                img.put_pixel(px, py, color);
            }
        }
    }
}

/// Malt eine Linie von a nach b (Bresenham-Algorithmus).
fn draw_line(img: &mut RgbImage, (ax, ay): (u32, u32), (bx, by): (u32, u32), color: Rgb<u8>) {
    let (mut x, mut y) = (ax as i64, ay as i64);
    let (bx, by) = (bx as i64, by as i64);
    let dx = (bx - x).abs();
    let dy = -(by - y).abs();
    let sx = if x < bx { 1 } else { -1 };
    let sy = if y < by { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        if x >= 0 && y >= 0 && (x as u32) < img.width() && (y as u32) < img.height() {
            img.put_pixel(x as u32, y as u32, color);
        }
        if x == bx && y == by {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}
