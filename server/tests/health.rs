mod common;

use std::sync::Arc;

use axum::http::StatusCode;
use common::{get_json, real_state, synthetic_state};
use server::state::AppState;

async fn assert_health_matches_buildings(state: Arc<AppState>) {
    let (buildings_status, buildings) = get_json(state.clone(), "/api/buildings").await;
    let (health_status, health) = get_json(state, "/api/health").await;

    assert_eq!(buildings_status, StatusCode::OK);
    assert_eq!(health_status, StatusCode::OK);
    assert_eq!(health["status"], "ok");

    let expected = buildings
        .as_array()
        .expect("expected buildings array")
        .len() as u64;
    assert_eq!(health["buildings_loaded"].as_u64(), Some(expected));
}

#[tokio::test]
async fn health_matches_buildings_synthetic() {
    assert_health_matches_buildings(synthetic_state()).await;
}

#[tokio::test]
async fn health_matches_buildings_real() {
    assert_health_matches_buildings(real_state()).await;
}
