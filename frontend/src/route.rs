//! Hilfsfunktionen für die Routen-Seite `/:id/route`.

use crate::search::filter_by_query;
use crate::types::RoomInfo;

/// Baut die Adresse der Routen-Seite, z. B. `/oett67/route?from=Ein%2FAusgang&to=A%20U101`.
/// Leere Räume werden weggelassen, `barrier_free` steht nur drin, wenn es an ist.
pub fn route_href(building_id: &str, from: &str, to: &str, barrier_free: bool) -> String {
    let mut params = Vec::new();
    if !from.is_empty() {
        params.push(format!("from={}", urlencoding::encode(from)));
    }
    if !to.is_empty() {
        params.push(format!("to={}", urlencoding::encode(to)));
    }
    if barrier_free {
        params.push("barrier_free=true".to_string());
    }

    let mut href = format!("/{}/route", urlencoding::encode(building_id));
    if !params.is_empty() {
        href.push('?');
        href.push_str(&params.join("&"));
    }
    href
}

/// Der Start, wenn man auf einen Raum klickt: der Eingang (`default_start`),
/// aber nur, wenn es diesen Raum wirklich gibt. Sonst leer (selbst auswählen).
pub fn start_room(default_start: &str, rooms: &[RoomInfo]) -> String {
    if rooms.iter().any(|room| room.name == default_start) {
        default_start.to_string()
    } else {
        String::new()
    }
}

/// Die Räume, die ein Suchfeld anbietet: passend zur Suche,
/// aber ohne den Raum, der im anderen Feld schon gewählt ist.
pub fn room_choices(names: &[String], query: &str, other: &str) -> Vec<String> {
    let without_other: Vec<String> = names.iter().filter(|n| *n != other).cloned().collect();
    filter_by_query(&without_other, query, |n| n.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Door;

    fn room(name: &str, doors: Vec<Door>) -> RoomInfo {
        RoomInfo {
            name: name.to_string(),
            doors,
        }
    }

    #[test]
    fn baut_routen_adresse() {
        assert_eq!(
            route_href("oett67", "Ein/Ausgang", "A U101", true),
            "/oett67/route?from=Ein%2FAusgang&to=A%20U101&barrier_free=true"
        );
        // Leerer Start und barrier_free aus: nur das Ziel steht drin.
        assert_eq!(
            route_href("oett67", "", "001", false),
            "/oett67/route?to=001"
        );
    }

    #[test]
    fn start_ist_der_eingang_falls_vorhanden() {
        let rooms = vec![room("001", vec![]), room("Ein/Ausgang", vec![])];
        assert_eq!(start_room("Ein/Ausgang", &rooms), "Ein/Ausgang");
        assert_eq!(start_room("Haupteingang", &rooms), "");
    }

    #[test]
    fn versteckt_den_anderen_raum() {
        let names = vec!["001".to_string(), "002".to_string(), "A U101".to_string()];
        assert_eq!(room_choices(&names, "00", "001"), vec!["002".to_string()]);
        assert_eq!(room_choices(&names, "", "A U101").len(), 2);
    }
}
