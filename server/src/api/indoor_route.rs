//! `GET /api/buildings/{id}/route` — computes an indoor route between two rooms.

use crate::state::AppState;
use parser::{Node, NodeId};

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Deserialize)]
pub(super) struct RouteQuery {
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
pub(super) struct RouteResponse {
    segments: Vec<RouteSegment>,
    total_cost: u32,
}

/// Uses engine::find_path for shortest route between `from` and `to` in building `id`.
/// Uses build_segments to split the path into per-floor segments and returns the RouteResponse
pub(super) async fn get_route(
    Path(id): Path<String>,
    Query(query): Query<RouteQuery>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<RouteResponse>, StatusCode> {
    let Some(data) = state.buildings.get(&id) else {
        return Err(StatusCode::NOT_FOUND);
    };

    if !data.graph.rooms.contains_key(&query.from) || !data.graph.rooms.contains_key(&query.to) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let Some(path_result) =
        engine::find_path(&data.graph, &query.from, &query.to, query.barrier_free)
    else {
        return Err(StatusCode::NOT_FOUND);
    };

    let Some(segments) = build_segments(&data.graph.nodes, &path_result.nodes) else {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    };

    Ok(Json(RouteResponse {
        segments,
        total_cost: path_result.total_cost,
    }))
}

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
