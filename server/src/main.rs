mod api;
mod state;

use std::process;

const BUILDINGS_DIR: &str = "data/buildings";

#[tokio::main]
async fn main() {
    let app_state = match state::load_buildings(BUILDINGS_DIR) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Failed to load buildings from '{BUILDINGS_DIR}': {err}");
            process::exit(1);
        }
    };

    println!("Loaded {} building(s)", app_state.buildings.len());
}
