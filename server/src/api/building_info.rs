//! `GET /api/buildings/{id}` — returns metadata, floors, and rooms for a single building.

use crate::state::{BuildingInfo, RoomInfo};
use serde::Serialize;

#[derive(Serialize)]
struct BuildingResponse {
    #[serde(flatten)]
    info: BuildingInfo,
    rooms: Vec<RoomInfo>,
}
