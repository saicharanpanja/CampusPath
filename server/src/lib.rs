//! CampusPath server library.
//!
//! Exposes application state, REST API routes, and router construction
//! for both the server binary and integration tests.

pub mod api;
pub mod state;

use axum::Router;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

pub const MAPS_DIR: &str = "data/maps";
pub const THUMBS_DIR: &str = "data/thumbs";
pub const COVERS_DIR: &str = "data/covers";

/// Builds the Axum router with `/api`, `/maps`, `/thumbs`, `/covers`, CORS, and shared `AppState`.
pub fn app(app_state: Arc<state::AppState>) -> Router {
    Router::new()
        .nest("/api", api::router())
        .nest_service("/maps", ServeDir::new(MAPS_DIR))
        .nest_service("/thumbs", ServeDir::new(THUMBS_DIR))
        .nest_service("/covers", ServeDir::new(COVERS_DIR))
        .layer(CorsLayer::permissive())
        .with_state(app_state)
}
