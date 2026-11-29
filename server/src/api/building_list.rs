//! `GET /api/buildings` — returns the list of available buildings.

use serde::Serialize;

#[derive(Serialize)]
struct BuildingSummary {
    id: String,
    name: String,
}
