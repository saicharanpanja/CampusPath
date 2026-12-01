//! `GET /api/buildings` — returns the list of available buildings.

use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use serde::Serialize;
use std::sync::Arc;

#[derive(Serialize)]
pub(crate) struct BuildingSummary {
    id: String,
    name: String,
}

/// `GET /api/buildings`
pub(crate) async fn get_buildings(
    State(state): State<Arc<AppState>>,
) -> Json<Vec<BuildingSummary>> {
    let mut list: Vec<BuildingSummary> = state
        .buildings
        .values()
        .map(|data| BuildingSummary {
            id: data.info.id.clone(),
            name: data.info.building.clone(),
        })
        .collect();

    list.sort_by(|a, b| a.name.cmp(&b.name));

    Json(list)
}
