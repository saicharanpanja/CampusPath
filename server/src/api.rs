//! HTTP API router and endpoint registration.
//!
//! Mounts all REST endpoints under `/api` with shared [`AppState`].

mod building_info;
mod building_list;
mod indoor_route;

use crate::state::AppState;
use axum::Router;
use axum::routing::get;
use std::sync::Arc;

pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/buildings", get(building_list::get_buildings))
        .route("/buildings/{id}", get(building_info::get_building_by_id))
        .route("/buildings/{id}/route", get(indoor_route::get_route))
}
