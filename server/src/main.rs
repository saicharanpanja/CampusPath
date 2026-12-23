//! CampusPath HTTP server.
//!
//! Loads building definitions at startup, serves the REST API under `/api`,
//! exposes static assets under `/maps`, `/thumbs`, and `/covers`, and serves
//! the frontend SPA from `frontend/dist` with an `index.html` fallback.
//!
//! Reads `BIND_ADDR` from the environment (default: `0.0.0.0:3000`).

use std::env;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use tokio::net::TcpListener;

const JSON_DIR: &str = "data/json";
const DEFAULT_BIND_ADDR: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> ExitCode {
    let start = Instant::now();
    let app_state = match server::state::load_buildings(JSON_DIR) {
        Ok(s) => Arc::new(s),
        Err(err) => {
            eprintln!("Error: failed to load buildings from '{JSON_DIR}': {err}");
            return ExitCode::FAILURE;
        }
    };

    println!(
        "Loaded {} building(s) from '{JSON_DIR}' in {:.2?}",
        app_state.buildings.len(),
        start.elapsed()
    );

    let app = server::app(app_state);

    // Bind after loading state so the port only opens once the server is ready to respond.
    let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| DEFAULT_BIND_ADDR.to_string());
    let listener = match TcpListener::bind(&bind_addr).await {
        Ok(l) => l,
        Err(err) => {
            eprintln!("Error: failed to bind to '{bind_addr}' (check BIND_ADDR): {err}");
            return ExitCode::FAILURE;
        }
    };

    // Must print before axum::serve(), which blocks until shutdown or error.
    println!("Server listening on http://{bind_addr}");
    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("Error: server stopped unexpectedly: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
