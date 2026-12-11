//! `GET /api/buildings/{id}` — returns metadata, floors, and rooms for a single building.

use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use parser::FloorInfo;
use serde::Serialize;
use std::sync::Arc;

#[derive(Serialize)]
pub(super) struct BuildingResponse {
    title: String,
    subtitle: String,
    cover: Option<String>,
    default_start: String,
    floors: Vec<FloorInfo>,
    rooms: Vec<String>,
}

pub(super) async fn get_building_by_id(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<BuildingResponse>, StatusCode> {
    let Some(data) = state.buildings.get(&id) else {
        return Err(StatusCode::NOT_FOUND);
    };

    Ok(Json(BuildingResponse {
        title: data.info.building.clone(),
        subtitle: data.info.subtitle.clone(),
        cover: data.info.cover.clone(),
        default_start: data.info.default_start.clone(),
        floors: data.info.floors.clone(),
        rooms: data.rooms.clone(),
    }))
}
