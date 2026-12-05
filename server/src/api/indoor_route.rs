//! `GET /api/buildings/{id}/route` — computes an indoor route between two rooms.

use parser::{Node, NodeId};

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

#[allow(dead_code)]
fn build_segments(nodes: &[Node], path: &[NodeId]) -> Option<Vec<RouteSegment>> {
    let mut segments: Vec<RouteSegment> = Vec::new();

    for &node_id in path {
        let node = nodes.get(node_id)?;

        match segments.last_mut() {
            Some(seg) if seg.floor == node.floor => {
                seg.points.push((node.x, node.y));
            }
            _ => {
                segments.push(RouteSegment {
                    floor: node.floor,
                    points: vec![(node.x, node.y)],
                });
            }
        }
    }

    Some(segments)
}
