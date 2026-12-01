//! `GET /api/buildings/{id}` — returns metadata, floors, and rooms for a single building.

use crate::state::{AppState, BuildingInfo, RoomInfo};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Serialize;
use std::sync::Arc;

#[derive(Serialize)]
pub(crate) struct BuildingResponse {
    #[serde(flatten)]
    info: BuildingInfo,
    rooms: Vec<RoomInfo>,
}

pub(crate) async fn get_building_by_id(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<BuildingResponse>, StatusCode> {
    let Some(data) = state.buildings.get(&id) else {
        return Err(StatusCode::NOT_FOUND);
    };

    Ok(Json(BuildingResponse {
        info: data.info.clone(),
        rooms: data.rooms.clone(),
    }))
}
