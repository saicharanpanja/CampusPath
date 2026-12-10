mod common;

use axum::http::StatusCode;
use common::{get_json, real_state, synthetic_state};

#[tokio::test]
async fn real_oett67_route_returns_200_and_valid_segment() {
    let (status, body) = get_json(
        real_state(),
        "/api/buildings/oett67/route?from=A%20U101&to=U160",
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert!(body["total_cost"].as_u64().unwrap() > 0);

    let segments = body["segments"]
        .as_array()
        .expect("expected segments array");
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0]["floor"], -2);
    assert!(segments[0]["points"].as_array().unwrap().len() >= 2);
}

#[tokio::test]
async fn real_oett67_same_room_returns_zero_cost_200() {
    let (status, body) = get_json(
        real_state(),
        "/api/buildings/oett67/route?from=A%20U101&to=A%20U101",
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total_cost"], 0);
    assert_eq!(body["segments"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn multifloor_normal_and_barrier_free_routes_return_200() {
    let state = synthetic_state();

    // 1. Normal route (barrier_free omitted / false): takes nearby stairs T1 at x=22 (cost = 15 + 300 = 315)
    let (status_normal, normal) = get_json(
        state.clone(),
        "/api/buildings/synth/route?from=R_START&to=R_GOAL",
    )
    .await;

    assert_eq!(status_normal, StatusCode::OK);
    let normal_cost = normal["total_cost"].as_u64().unwrap();
    assert_eq!(normal_cost, 315);

    let normal_segments = normal["segments"].as_array().unwrap();
    assert_eq!(
        normal_segments.len(),
        2,
        "expected 2 floor segments (EG -> OG1)"
    );
    assert_eq!(normal_segments[0]["floor"], 0);
    assert_eq!(normal_segments[1]["floor"], 2);

    // 2. Barrier-free route (barrier_free=true): skips stairs T1, detours to elevator E1 at x=127 (cost = 120 + 250 + 105 = 475)
    let (status_bf, bf) = get_json(
        state,
        "/api/buildings/synth/route?from=R_START&to=R_GOAL&barrier_free=true",
    )
    .await;

    assert_eq!(status_bf, StatusCode::OK);
    let bf_cost = bf["total_cost"].as_u64().unwrap();
    assert_eq!(bf_cost, 475);
    assert!(
        bf_cost > normal_cost,
        "barrier-free detour via elevator ({bf_cost}) should cost more than stairs ({normal_cost})"
    );

    let bf_segments = bf["segments"].as_array().unwrap();
    assert_eq!(bf_segments.len(), 2);
    assert_eq!(bf_segments[0]["floor"], 0);
    assert_eq!(bf_segments[1]["floor"], 2);
    // Verify the EG segment actually reaches the elevator at x = 127
    assert_eq!(
        bf_segments[0]["points"].as_array().unwrap().last().unwrap()[0],
        127
    );
}

#[tokio::test]
async fn invalid_room_returns_400() {
    let state = real_state();

    let (status_to, _) = get_json(
        state.clone(),
        "/api/buildings/oett67/route?from=A%20U101&to=NON_EXISTENT_999",
    )
    .await;
    assert_eq!(status_to, StatusCode::BAD_REQUEST);

    let (status_from, _) = get_json(
        state,
        "/api/buildings/oett67/route?from=NON_EXISTENT_999&to=U160",
    )
    .await;
    assert_eq!(status_from, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn unknown_building_route_returns_404() {
    let (status, _) = get_json(
        real_state(),
        "/api/buildings/unknown_building/route?from=A%20U101&to=U160",
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unreachable_route_returns_404() {
    let state = synthetic_state();

    // 1. Disconnected room behind a wall gap on the same floor
    let (status_wall, _) = get_json(
        state.clone(),
        "/api/buildings/synth/route?from=R_START&to=R_ISOLATED",
    )
    .await;
    assert_eq!(status_wall, StatusCode::NOT_FOUND);

    // 2. Multi-floor building with stairs only when barrier_free=true is requested
    let (status_no_lift, _) = get_json(
        state,
        "/api/buildings/stairs_only/route?from=R_START&to=R_GOAL&barrier_free=true",
    )
    .await;
    assert_eq!(status_no_lift, StatusCode::NOT_FOUND);
}
