//! Health check endpoint returning server status and loaded building count.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use crate::state::AppState;

/// Response payload for `GET /api/health`.
#[derive(Serialize)]
pub(super) struct HealthResponse {
    status: &'static str,
    buildings_loaded: usize,
}

/// Returns `200 OK` with server status and the number of loaded buildings.
pub(super) async fn get_health(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        buildings_loaded: state.buildings.len(),
    })
}
