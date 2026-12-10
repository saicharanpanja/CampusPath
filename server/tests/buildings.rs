mod common;

use axum::http::StatusCode;
use common::{get_json, real_state};

#[tokio::test]
async fn get_buildings_returns_200_and_sorted_list() {
    let (status, body) = get_json(real_state(), "/api/buildings").await;
    assert_eq!(status, StatusCode::OK);

    let buildings = body.as_array().expect("expected JSON array of buildings");
    assert!(!buildings.is_empty(), "expected at least one building");

    // Verify expected real buildings exist
    let ids: Vec<&str> = buildings
        .iter()
        .map(|b| b["id"].as_str().expect("missing building id"))
        .collect();
    assert!(ids.contains(&"oett67"));

    // Verify deterministic ascending sort order by building name
    let names: Vec<&str> = buildings
        .iter()
        .map(|b| b["name"].as_str().expect("missing building name"))
        .collect();
    assert!(
        names.windows(2).all(|w| w[0] <= w[1]),
        "buildings should be sorted by name, got: {names:?}"
    );
}

#[tokio::test]
async fn get_building_by_id_returns_floors_and_rooms_200() {
    let (status, body) = get_json(real_state(), "/api/buildings/oett67").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["id"], "oett67");
    assert_eq!(body["building"], "Oettingenstraße 67");

    let floors = body["floors"].as_array().expect("expected floors array");
    assert!(!floors.is_empty());
    for floor in floors {
        assert!(floor["floor"].is_i64());
        assert!(floor["label"].is_string());
        assert!(floor["map"].is_string());
        assert!(floor["width"].as_u64().unwrap() > 0);
        assert!(floor["height"].as_u64().unwrap() > 0);
        // Parser-only fields must not leak into API responses
        assert!(floor.get("mask").is_none());
        assert!(floor.get("rooms").is_none());
        assert!(floor.get("stairs").is_none());
        assert!(floor.get("elevators").is_none());
    }

    let rooms = body["rooms"].as_array().expect("expected rooms array");
    assert!(!rooms.is_empty());

    let room_names: Vec<&str> = rooms
        .iter()
        .map(|r| r["name"].as_str().expect("missing room name"))
        .collect();
    assert!(room_names.contains(&"A U101"));
    assert!(room_names.contains(&"U160"));
    assert!(
        room_names.windows(2).all(|w| w[0] <= w[1]),
        "rooms should be sorted alphabetically"
    );
}

#[tokio::test]
async fn get_unknown_building_returns_404() {
    let (status, _) = get_json(real_state(), "/api/buildings/does_not_exist").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
