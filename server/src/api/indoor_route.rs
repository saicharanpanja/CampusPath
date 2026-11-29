//! `GET /api/buildings/{id}/route` — computes a floor-by-floor path between two rooms.

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct RouteQuery {
    from: String,
    to: String,
    #[serde(default)]
    barrier_free: bool,
}

#[derive(Serialize)]
struct RouteSegment {
    floor: i8,
    points: Vec<(u32, u32)>,
}

#[derive(Serialize)]
struct RouteResponse {
    segments: Vec<RouteSegment>,
    total_cost: u32,
}
