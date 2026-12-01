//! Beispieldaten, bis wir in Sprint 2 den echten Server anbinden.

use crate::types::{BuildingSummary, Door, RoomInfo};

pub fn sample_buildings() -> Vec<BuildingSummary> {
    vec![
        BuildingSummary {
            id: "oett67".to_string(),
            name: "Oettingenstraße 67".to_string(),
        },
        BuildingSummary {
            id: "gsp1".to_string(),
            name: "Geschwister-Scholl-Platz 1".to_string(),
        },
    ]
}

pub fn sample_rooms(building_id: &str) -> Vec<RoomInfo> {
    let rooms: &[(&str, i8, u32, u32)] = match building_id {
        "oett67" => &[
            ("A U101", -2, 7964, 3011),
            ("A U103", -2, 8023, 3089),
            ("B U101", -2, 7560, 3668),
            ("C U102", -2, 6808, 3571),
            ("D U101", -2, 5792, 3587),
            ("U120", -2, 7271, 3011),
            ("U122", -2, 7136, 3074),
        ],
        "gsp1" => &[
            ("U 112", -2, 1840, 2210),
            ("A 014", 0, 1500, 2100),
            ("A 030", 0, 3400, 3100),
            ("A 050", 1, 1900, 1300),
        ],
        _ => &[],
    };

    rooms
        .iter()
        .map(|&(name, floor, x, y)| RoomInfo {
            name: name.to_string(),
            doors: vec![Door { floor, x, y }],
        })
        .collect()
}
