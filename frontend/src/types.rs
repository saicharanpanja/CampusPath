use serde::Deserialize;

// ---------- UI-Zustand ----------

/// Was die Sidebar gerade anzeigt.
#[derive(Clone, Debug, PartialEq)]
pub enum SidebarMode {
    /// Liste aller Gebäude
    Buildings,
    /// Liste der Räume eines Gebäudes (id z. B. "oett67")
    Rooms { building_id: String },
}

/// Kartenausschnitt: Verschiebung in Bildschirm-Pixeln und Zoom (1.0 = Originalgröße).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub pan_x: f64,
    pub pan_y: f64,
    pub zoom: f64,
}

impl Default for Viewport {
    fn default() -> Self {
        Viewport {
            pan_x: 0.0,
            pan_y: 0.0,
            zoom: 1.0,
        }
    }
}

/// Start und Ziel, die der Nutzer gerade auswählt (noch keine fertige Route).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavDraft {
    pub from: Option<String>,
    pub to: Option<String>,
    pub barrier_free: bool,
}

// ---------- Antworten vom Server ----------

/// GET /api/buildings  ->  Vec<BuildingSummary>
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct BuildingSummary {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub thumbnail: Option<String>,
}

/// GET /api/buildings/{id}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct BuildingResponse {
    pub title: String,
    pub subtitle: String,
    pub cover: Option<String>,
    pub default_start: String,
    pub floors: Vec<FloorInfo>,
    pub rooms: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FloorInfo {
    pub floor: i8,
    pub label: String,
    pub map: String,
    pub width: u32,
    pub height: u32,
}

/// GET /api/buildings/{id}/route?from=..&to=..&barrier_free=..
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RouteResponse {
    pub segments: Vec<RouteSegment>,
    pub total_cost: u32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RouteSegment {
    pub floor: i8,
    pub points: Vec<(u32, u32)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_building_response() {
        // So ungefähr wird der Server antworten (gekürzt).
        let json = r#"{
                "title": "Oettingenstraße 67",
                "subtitle": "München · Englischer Garten",
                "default_start": "Ein/Ausgang",
                "floors": [
                    { "floor": -2, "label": "UG1", "map": "/maps/oett67_ug1.webp",
                      "width": 9000, "height": 5000, "mask": "data/masks/oett67_ug1.png" }
                ],
            "rooms": [
                "A U101"
            ]
        }"#;

        let response: BuildingResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.floors[0].label, "UG1");
        assert_eq!(response.rooms[0], "A U101");
    }

    #[test]
    fn startwerte_sind_sinnvoll() {
        assert_eq!(Viewport::default().zoom, 1.0);
        assert_eq!(NavDraft::default().from, None);
    }

    #[test]
    fn liest_route_response() {
        let json =
            r#"{ "segments": [ { "floor": -2, "points": [[1, 2], [3, 4]] } ], "total_cost": 42 }"#;
        let route: RouteResponse = serde_json::from_str(json).unwrap();
        assert_eq!(route.segments[0].points[1], (3, 4));
        assert_eq!(route.total_cost, 42);
    }
}
