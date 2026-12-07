use crate::types::{BuildingResponse, BuildingSummary, RouteResponse};
use gloo_net::http::Request;
use serde::de::DeserializeOwned;

// A Generic fn
// uses gloo_net to use browser fetch() fn as simple rust async/await fn for HTTP Requests
// HTTP HEADER: GET
// Arguments: String = Request URL
// Return: T, String = Json, Response Code
async fn fetch_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let response = Request::get(url)
        .send()
        .await
        .map_err(|err| format!("Network error: {err}"))?;

    if !response.ok() {
        let status = response.status();
        let text = response.status_text();
        return if text.is_empty() {
            Err(format!("HTTP {status}"))
        } else {
            Err(format!("HTTP {status} ({text})"))
        };
    }

    response
        .json::<T>()
        .await
        .map_err(|err| format!("Failed to parse response: {err}"))
}

/// GET /api/buildings
/// Fetches the building list
/// Uses helper fn to build the Request URL
pub async fn fetch_buildings() -> Result<Vec<BuildingSummary>, String> {
    fetch_json(&buildings_url()).await
}

fn buildings_url() -> String {
    "/api/buildings".to_string()
}

/// GET /api/buildings/{id}
/// Fetches the building info (Rooms, Floors)
/// Uses helper fn to build the Request URL
pub async fn fetch_building(id: &str) -> Result<BuildingResponse, String> {
    fetch_json(&building_url(id)).await
}

fn building_url(building_id: &str) -> String {
    format!("/api/buildings/{}", urlencoding::encode(building_id))
}

/// GET /api/buildings/{id}/route?...
/// Fetches the shortest route
/// Uses helper fn to build the Request URL
pub async fn fetch_route(
    building_id: &str,
    from: &str,
    to: &str,
    barrier_free: bool,
) -> Result<RouteResponse, String> {
    let url = route_url(building_id, from, to, barrier_free);
    fetch_json(&url).await
}

fn route_url(building_id: &str, from: &str, to: &str, barrier_free: bool) -> String {
    format!(
        "/api/buildings/{}/route?from={}&to={}&barrier_free={}",
        urlencoding::encode(building_id),
        urlencoding::encode(from),
        urlencoding::encode(to),
        barrier_free
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_spaces_in_route_url() {
        assert_eq!(
            route_url("gsp1", "A 014", "A U101", true),
            "/api/buildings/gsp1/route?from=A%20014&to=A%20U101&barrier_free=true"
        );
    }

    #[test]
    fn builds_building_urls() {
        assert_eq!(buildings_url(), "/api/buildings");
        assert_eq!(building_url("oett67"), "/api/buildings/oett67");
    }
}
