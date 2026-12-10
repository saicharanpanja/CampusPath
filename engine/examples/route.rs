//! Zeigt einen Weg im echten Gebäude an.
//!
//! Aufruf aus dem Projektordner:
//! `cargo run -p engine --example route -- "A U101" "C U106"`
//! Barrierefrei: als drittes Argument `bf` anhängen.

use engine::find_path;
use parser::build_graph;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("Aufruf: cargo run -p engine --example route -- <Start> <Ziel> [bf]");
        return;
    }
    let start = &args[1];
    let goal = &args[2];
    let barrier_free = args.get(3).is_some_and(|arg| arg == "bf");

    // Die Pfade in der JSON gehen vom Projektordner aus.
    std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .expect("in den Projektordner wechseln");
    let (graph, _) = build_graph("data/buildings/oett67.json").expect("oett67.json laden");

    match find_path(&graph, start, goal, barrier_free) {
        Some(result) => {
            println!("Weg von {start} nach {goal} (barrierefrei: {barrier_free})");
            println!("Kosten: {}", result.total_cost);
            println!("Knoten: {}", result.nodes.len());
            let first = &graph.nodes[result.nodes[0]];
            let last = &graph.nodes[*result.nodes.last().unwrap()];
            println!(
                "Start bei ({}, {}), Stockwerk {}",
                first.x, first.y, first.floor
            );
            println!(
                "Ziel bei ({}, {}), Stockwerk {}",
                last.x, last.y, last.floor
            );
        }
        None => println!("Kein Weg von {start} nach {goal} gefunden."),
    }
}
