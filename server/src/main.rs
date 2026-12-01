mod api;
mod state;

use axum::Router;
use std::process;
use std::sync::Arc;
use tokio::net::TcpListener;

const BUILDINGS_DIR: &str = "data/buildings";
const BIND_ADDR: &str = "0.0.0.0:3000";

#[tokio::main]
async fn main() {
    let app_state = match state::load_buildings(BUILDINGS_DIR) {
        Ok(s) => Arc::new(s),
        Err(err) => {
            eprintln!("Failed to load buildings from '{BUILDINGS_DIR}': {err}");
            process::exit(1);
        }
    };

    println!("Loaded {} building(s)", app_state.buildings.len());

    let app = Router::new()
        .nest("/api", api::router())
        .with_state(app_state);

    let listener = match TcpListener::bind(BIND_ADDR).await {
        Ok(l) => l,
        Err(err) => {
            eprintln!("Failed to bind to {BIND_ADDR}: {err}");
            process::exit(1);
        }
    };

    println!("Server listening on http://{BIND_ADDR}");

    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("Server error: {err}");
        process::exit(1);
    }
}
