//! `GET /api/buildings` — returns the list of available buildings.

use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use serde::Serialize;
use std::sync::Arc;

#[derive(Serialize)]
pub(super) struct BuildingSummary {
    id: String,
    title: String,
    subtitle: String,
    thumbnail: Option<String>,
}

/// `GET /api/buildings`
pub(super) async fn get_buildings(
    State(state): State<Arc<AppState>>,
) -> Json<Vec<BuildingSummary>> {
    let mut list: Vec<BuildingSummary> = state
        .buildings
        .values()
        .map(|data| BuildingSummary {
            id: data.info.id.clone(),
            title: data.info.building.clone(),
            subtitle: data.info.subtitle.clone(),
            thumbnail: data.info.thumbnail.clone(),
        })
        .collect();

    list.sort_by(|a, b| a.title.cmp(&b.title));

    Json(list)
}
