mod common;

use axum::http::StatusCode;
use common::{encode_query, floor_dimensions, get_json, real_state, synthetic_state};
use serde_json::{Value, json};
use std::collections::HashMap;

fn assert_valid_route_geometry(
    body: &Value,
    dims: &HashMap<i64, (u64, u64)>,
    building_id: &str,
    from: &str,
    to: &str,
) {
    let segments = body["segments"]
        .as_array()
        .expect("expected segments array");
    assert!(
        !segments.is_empty(),
        "empty segments for {building_id}: {from} -> {to}"
    );

    let mut prev_floor: Option<i64> = None;
    for seg in segments {
        let floor = seg["floor"].as_i64().expect("missing segment floor");
        let &(max_w, max_h) = dims
            .get(&floor)
            .unwrap_or_else(|| panic!("segment floor {floor} not declared in {building_id}"));

        if let Some(prev) = prev_floor {
            assert_ne!(
                prev, floor,
                "consecutive segments on same floor {floor} for {building_id}: {from} -> {to}"
            );
        }
        prev_floor = Some(floor);

        let points = seg["points"].as_array().expect("expected points array");
        assert!(
            points.len() >= 2,
            "segment on floor {floor} needs >= 2 points"
        );
        for pt in points {
            let coords = pt.as_array().expect("point must be [x, y]");
            let x = coords[0].as_u64().expect("x must be u64");
            let y = coords[1].as_u64().expect("y must be u64");
            assert!(
                x < max_w && y < max_h,
                "point ({x}, {y}) out of floor {floor} bounds ({max_w}x{max_h})"
            );
        }
    }
}

#[tokio::test]
async fn real_buildings_route_from_default_start_and_discover_multifloor_paths() {
    let state = real_state();
    let (_, list_body) = get_json(state.clone(), "/api/buildings").await;
    let summaries = list_body.as_array().expect("expected buildings array");

    let mut found_real_multifloor = false;

    for summary in summaries {
        let id = summary["id"].as_str().unwrap();
        let (_, detail) = get_json(state.clone(), &format!("/api/buildings/{id}")).await;
        let dims = floor_dimensions(&detail);

        let rooms: Vec<&str> = detail["rooms"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().unwrap())
            .collect();

        let default_start = detail["default_start"].as_str().unwrap_or("");
        let start = if !default_start.is_empty() {
            default_start
        } else {
            rooms[0]
        };

        // Sample rooms evenly across the sorted list to cover multiple floors/wings
        let sample_indices = [
            0,
            rooms.len() / 4,
            rooms.len() / 2,
            (rooms.len() * 3) / 4,
            rooms.len() - 1,
        ];
        let mut targets: Vec<&str> = sample_indices
            .into_iter()
            .filter_map(|idx| rooms.get(idx).copied())
            .filter(|&r| r != start)
            .collect();
        targets.dedup();

        for target in targets {
            let uri = format!(
                "/api/buildings/{id}/route?from={}&to={}",
                encode_query(start),
                encode_query(target)
            );
            let (status, body) = get_json(state.clone(), &uri).await;
            assert_eq!(status, StatusCode::OK, "route failed for {uri}");
            assert!(body["total_cost"].as_u64().unwrap() > 0);
            assert_valid_route_geometry(&body, &dims, id, start, target);

            // If this route spans multiple floors, also verify barrier_free=true behavior
            if body["segments"].as_array().unwrap().len() >= 2 && !found_real_multifloor {
                found_real_multifloor = true;
                let normal_cost = body["total_cost"].as_u64().unwrap();

                let bf_uri = format!("{uri}&barrier_free=true");
                let (bf_status, bf_body) = get_json(state.clone(), &bf_uri).await;
                assert_eq!(
                    bf_status,
                    StatusCode::OK,
                    "barrier-free multifloor route failed for {bf_uri}"
                );
                let bf_cost = bf_body["total_cost"].as_u64().unwrap();
                assert!(
                    bf_cost >= normal_cost,
                    "barrier-free cost ({bf_cost}) should be >= normal cost ({normal_cost})"
                );
                assert_valid_route_geometry(&bf_body, &dims, id, start, target);
            }
        }
    }

    assert!(
        found_real_multifloor,
        "expected at least one real building in data/json to exercise a multi-floor route"
    );
}

#[tokio::test]
async fn real_buildings_same_room_returns_zero_cost() {
    let state = real_state();
    let (_, list_body) = get_json(state.clone(), "/api/buildings").await;

    for summary in list_body.as_array().unwrap() {
        let id = summary["id"].as_str().unwrap();
        let (_, detail) = get_json(state.clone(), &format!("/api/buildings/{id}")).await;
        let rooms = detail["rooms"].as_array().unwrap();
        let start = detail["default_start"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| rooms[0].as_str().unwrap());

        let encoded = encode_query(start);
        let uri = format!("/api/buildings/{id}/route?from={encoded}&to={encoded}");
        let (status, body) = get_json(state.clone(), &uri).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["total_cost"], 0);
        assert_eq!(body["segments"].as_array().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn multifloor_normal_and_barrier_free_routes_return_200() {
    let state = synthetic_state();

    // 1. Normal route: uses nearby stairs T1 at (22, 37)
    let (status_normal, normal) = get_json(
        state.clone(),
        "/api/buildings/synth/route?from=R_START&to=R_GOAL",
    )
    .await;

    assert_eq!(status_normal, StatusCode::OK);
    let normal_cost = normal["total_cost"].as_u64().unwrap();
    assert!(normal_cost > 0);

    let normal_segments = normal["segments"].as_array().unwrap();
    assert_eq!(normal_segments.len(), 2);
    assert_eq!(normal_segments[0]["floor"], 0);
    assert_eq!(normal_segments[1]["floor"], 2);
    assert_eq!(
        normal_segments[0]["points"]
            .as_array()
            .unwrap()
            .last()
            .unwrap(),
        &json!([22, 37])
    );
    assert_eq!(
        normal_segments[1]["points"]
            .as_array()
            .unwrap()
            .first()
            .unwrap(),
        &json!([22, 37])
    );

    // 2. Barrier-free route: skips stairs T1 and detours to elevator E1 at (127, 37)
    let (status_bf, bf) = get_json(
        state,
        "/api/buildings/synth/route?from=R_START&to=R_GOAL&barrier_free=true",
    )
    .await;

    assert_eq!(status_bf, StatusCode::OK);
    let bf_cost = bf["total_cost"].as_u64().unwrap();
    assert!(
        bf_cost > normal_cost,
        "barrier-free detour via elevator ({bf_cost}) should cost more than stairs ({normal_cost})"
    );

    let bf_segments = bf["segments"].as_array().unwrap();
    assert_eq!(bf_segments.len(), 2);
    assert_eq!(bf_segments[0]["floor"], 0);
    assert_eq!(bf_segments[1]["floor"], 2);
    assert_eq!(
        bf_segments[0]["points"].as_array().unwrap().last().unwrap(),
        &json!([127, 37])
    );
    assert_eq!(
        bf_segments[1]["points"]
            .as_array()
            .unwrap()
            .first()
            .unwrap(),
        &json!([127, 37])
    );
}

#[tokio::test]
async fn invalid_room_and_unknown_building_return_expected_errors() {
    let state = real_state();
    let (_, list_body) = get_json(state.clone(), "/api/buildings").await;
    let first = &list_body.as_array().unwrap()[0];
    let id = first["id"].as_str().unwrap();

    let (_, detail) = get_json(state.clone(), &format!("/api/buildings/{id}")).await;
    let valid_room = encode_query(detail["rooms"].as_array().unwrap()[0].as_str().unwrap());

    let (status_to, _) = get_json(
        state.clone(),
        &format!("/api/buildings/{id}/route?from={valid_room}&to=NON_EXISTENT_999"),
    )
    .await;
    assert_eq!(status_to, StatusCode::BAD_REQUEST);

    let (status_from, _) = get_json(
        state.clone(),
        &format!("/api/buildings/{id}/route?from=NON_EXISTENT_999&to={valid_room}"),
    )
    .await;
    assert_eq!(status_from, StatusCode::BAD_REQUEST);

    let (status_building, _) = get_json(
        state,
        &format!("/api/buildings/unknown_building/route?from={valid_room}&to={valid_room}"),
    )
    .await;
    assert_eq!(status_building, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unreachable_route_returns_404() {
    let state = synthetic_state();

    let (status_wall, _) = get_json(
        state.clone(),
        "/api/buildings/synth/route?from=R_START&to=R_ISOLATED",
    )
    .await;
    assert_eq!(status_wall, StatusCode::NOT_FOUND);

    let (status_no_lift, _) = get_json(
        state,
        "/api/buildings/stairs_only/route?from=R_START&to=R_GOAL&barrier_free=true",
    )
    .await;
    assert_eq!(status_no_lift, StatusCode::NOT_FOUND);
}
