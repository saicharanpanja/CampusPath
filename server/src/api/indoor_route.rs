//! `GET /api/buildings/{id}/route` — computes an indoor route between two rooms.

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

#[allow(dead_code)]
#[derive(Deserialize)]
struct RouteQuery {
    from: String,
    to: String,
    #[serde(default)]
    barrier_free: bool,
}

#[allow(dead_code)]
#[derive(Serialize)]
struct RouteSegment {
    floor: i8,
    points: Vec<(u32, u32)>,
}

#[allow(dead_code)]
#[derive(Serialize)]
struct RouteResponse {
    segments: Vec<RouteSegment>,
    total_cost: u32,
}

pub(super) async fn get_route() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}
