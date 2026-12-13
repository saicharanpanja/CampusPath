mod common;

use axum::http::StatusCode;
use common::{get_bytes, get_json, real_state};
use std::collections::HashSet;

#[tokio::test]
async fn get_buildings_returns_sorted_summaries_and_valid_thumbnails() {
    let state = real_state();

    let (status, body) = get_json(state.clone(), "/api/buildings").await;
    assert_eq!(status, StatusCode::OK);

    let buildings = body.as_array().expect("expected JSON array of buildings");
    assert!(!buildings.is_empty(), "expected at least one building");

    let mut seen_ids = HashSet::new();
    let mut titles = Vec::with_capacity(buildings.len());

    for b in buildings {
        let id = b["id"].as_str().expect("missing building id");
        let title = b["title"].as_str().expect("missing building title");

        assert!(!id.is_empty());
        assert!(!title.is_empty());
        assert!(seen_ids.insert(id), "duplicate building id: {id}");
        assert!(
            b["subtitle"].is_string(),
            "subtitle must be a string for {id}"
        );
        assert!(
            b.get("thumbnail").is_some(),
            "thumbnail key missing for {id}"
        );

        if let Some(thumb_url) = b["thumbnail"].as_str() {
            let (asset_status, bytes) = get_bytes(state.clone(), thumb_url).await;
            assert_eq!(asset_status, StatusCode::OK, "failed to fetch {thumb_url}");
            assert!(!bytes.is_empty(), "empty thumbnail asset at {thumb_url}");
        }

        titles.push(title);
    }

    assert!(
        titles.windows(2).all(|w| w[0] <= w[1]),
        "buildings should be sorted ascending by title, got: {titles:?}"
    );
}

#[tokio::test]
async fn all_buildings_satisfy_detail_schema_and_asset_invariants() {
    let state = real_state();
    let (_, list_body) = get_json(state.clone(), "/api/buildings").await;
    let summaries = list_body.as_array().expect("expected buildings array");

    for summary in summaries {
        let id = summary["id"].as_str().unwrap();
        let expected_title = summary["title"].as_str().unwrap();

        let (status, detail) = get_json(state.clone(), &format!("/api/buildings/{id}")).await;
        assert_eq!(status, StatusCode::OK, "GET /api/buildings/{id} failed");
        assert_eq!(detail["title"], expected_title);
        assert!(detail["subtitle"].is_string());
        assert!(detail.get("cover").is_some());

        // Redundant BuildingSummary fields must not appear on BuildingResponse
        assert!(detail.get("id").is_none(), "id leaked into detail for {id}");
        assert!(
            detail.get("thumbnail").is_none(),
            "thumbnail leaked into detail for {id}"
        );

        if let Some(cover_url) = detail["cover"].as_str() {
            let (asset_status, bytes) = get_bytes(state.clone(), cover_url).await;
            assert_eq!(asset_status, StatusCode::OK, "failed to fetch {cover_url}");
            assert!(!bytes.is_empty(), "empty cover asset at {cover_url}");
        }

        let floors = detail["floors"].as_array().expect("expected floors array");
        assert!(!floors.is_empty(), "building {id} has no floors");

        let mut seen_floors = HashSet::new();
        for floor in floors {
            let floor_num = floor["floor"].as_i64().expect("missing floor number");
            assert!(
                seen_floors.insert(floor_num),
                "duplicate floor {floor_num} in {id}"
            );
            assert!(!floor["label"].as_str().unwrap_or("").is_empty());
            assert!(floor["width"].as_u64().unwrap() > 0);
            assert!(floor["height"].as_u64().unwrap() > 0);

            // Parser-only fields must not leak into API responses
            assert!(floor.get("mask").is_none());
            assert!(floor.get("rooms").is_none());
            assert!(floor.get("stairs").is_none());
            assert!(floor.get("elevators").is_none());

            let map_url = floor["map"].as_str().expect("missing floor map URL");
            let (map_status, bytes) = get_bytes(state.clone(), map_url).await;
            assert_eq!(map_status, StatusCode::OK, "failed to fetch {map_url}");
            assert!(!bytes.is_empty(), "empty map asset at {map_url}");
        }

        let rooms = detail["rooms"].as_array().expect("expected rooms array");
        assert!(!rooms.is_empty(), "building {id} has no rooms");

        let room_names: Vec<&str> = rooms
            .iter()
            .map(|r| r.as_str().expect("room entry must be a plain string"))
            .collect();
        assert!(
            room_names.windows(2).all(|w| w[0] < w[1]),
            "rooms in {id} must be strictly sorted and unique"
        );

        let default_start = detail["default_start"]
            .as_str()
            .expect("default_start must be a string");
        if !default_start.is_empty() {
            assert!(
                room_names.contains(&default_start),
                "default_start '{default_start}' not found in {id} rooms"
            );
        }
    }
}

#[tokio::test]
async fn unknown_building_and_missing_assets_return_404() {
    let state = real_state();

    let (building_status, _) = get_json(state.clone(), "/api/buildings/does_not_exist").await;
    assert_eq!(building_status, StatusCode::NOT_FOUND);

    let (thumb_status, _) = get_bytes(state.clone(), "/thumbs/does_not_exist.webp").await;
    assert_eq!(thumb_status, StatusCode::NOT_FOUND);

    let (cover_status, _) = get_bytes(state, "/covers/does_not_exist.webp").await;
    assert_eq!(cover_status, StatusCode::NOT_FOUND);
}
