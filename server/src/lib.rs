//! CampusPath server library.
//!
//! Exposes application state and router construction (REST API, static assets,
//! and SPA frontend fallback) for the server binary and integration tests.

mod api;
pub mod state;

use std::sync::Arc;

use axum::Router;
use tower_http::compression::CompressionLayer;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

const MAPS_DIR: &str = "data/maps";
const THUMBS_DIR: &str = "data/thumbs";
const COVERS_DIR: &str = "data/covers";
const DIST_DIR: &str = "frontend/dist";

/// Builds the Axum router serving the API, static assets, and SPA frontend.
///
/// Mounts `/api`, `/maps`, `/thumbs`, and `/covers`, with a `frontend/dist`
/// `index.html` fallback, gzip and Brotli compression, and permissive CORS.
pub fn app(app_state: Arc<state::AppState>) -> Router {
    Router::new()
        .nest("/api", api::router())
        .nest_service("/maps", ServeDir::new(MAPS_DIR))
        .nest_service("/thumbs", ServeDir::new(THUMBS_DIR))
        .nest_service("/covers", ServeDir::new(COVERS_DIR))
        .fallback_service(
            ServeDir::new(DIST_DIR)
                .precompressed_br()
                .precompressed_gzip()
                .fallback(
                    ServeFile::new(format!("{DIST_DIR}/index.html"))
                        .precompressed_br()
                        .precompressed_gzip(),
                ),
        )
        .layer(CompressionLayer::new())
        .layer(CorsLayer::permissive())
        .with_state(app_state)
}
