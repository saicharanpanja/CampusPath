//! HTTP API router and endpoint registration.
//!
//! Defines all REST endpoints (nested under `/api`) with shared [`AppState`],
//! returning `404 Not Found` for unmatched API paths.

mod building_info;
mod building_list;
mod health;
mod indoor_route;

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;

use crate::state::AppState;

/// Builds the API router with a `404` fallback for unmatched paths.
pub(super) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/buildings", get(building_list::get_buildings))
        .route("/buildings/{id}", get(building_info::get_building_by_id))
        .route("/buildings/{id}/route", get(indoor_route::get_route))
        .route("/health", get(health::get_health))
        .fallback(|| async { StatusCode::NOT_FOUND })
}
