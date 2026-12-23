//! Hilfsfunktionen für die Routen-Seite `/:id/route`.

use crate::search::filter_by_query;
use crate::types::RouteResponse;
use crate::viewport::MIN_ZOOM;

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

/// Die Räume, die ein Suchfeld anbietet: passend zur Suche,
/// aber ohne den Raum, der im anderen Feld schon gewählt ist.
pub fn room_choices(names: &[String], query: &str, other: &str) -> Vec<String> {
    let without_other: Vec<String> = names.iter().filter(|n| *n != other).cloned().collect();
    filter_by_query(&without_other, query, |n| n.as_str())
}

/// Ein roter Kreis auf der Karte (Start oder Ziel der Route).
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub floor: i8,
    pub x: u32,
    pub y: u32,
}

/// Die roten Markierungen: Start- und Endpunkt der Route (ohne Route keine).
pub fn route_markers(route: Option<&RouteResponse>) -> Vec<Marker> {
    let Some(route) = route else {
        return Vec::new();
    };
    let first = route.segments.first();
    let last = route.segments.last();
    let start = first.and_then(|s| {
        s.points.first().map(|&(x, y)| Marker {
            floor: s.floor,
            x,
            y,
        })
    });
    let end = last.and_then(|s| {
        s.points.last().map(|&(x, y)| Marker {
            floor: s.floor,
            x,
            y,
        })
    });
    start.into_iter().chain(end).collect()
}

/// Rechnet eine Größe in Bildschirm-Pixeln in Kartenpixel um.
/// So sind Punkte und Marker bei jeder Zoomstufe gleich groß auf dem Bildschirm.
pub fn screen_px(px: f64, zoom: f64) -> f64 {
    px / zoom.max(MIN_ZOOM)
}

/// Punkte für die gepunktete Linie: alle `spacing` Kartenpixel ein Punkt entlang der Route.
pub fn dots_along(points: &[(u32, u32)], spacing: f64) -> Vec<(f64, f64)> {
    let mut dots = Vec::new();
    let Some(&(x, y)) = points.first() else {
        return dots;
    };
    dots.push((x as f64, y as f64));
    if spacing <= 0.0 {
        return dots;
    }

    // Wie weit es noch bis zum nächsten Punkt ist.
    let mut rest = spacing;
    for pair in points.windows(2) {
        let (ax, ay) = (pair[0].0 as f64, pair[0].1 as f64);
        let (bx, by) = (pair[1].0 as f64, pair[1].1 as f64);
        let length = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();

        // Auf diesem Stück so viele Punkte setzen, wie hineinpassen.
        let mut walked = 0.0;
        while length - walked >= rest {
            walked += rest;
            let t = walked / length;
            dots.push((ax + (bx - ax) * t, ay + (by - ay) * t));
            rest = spacing;
        }
        rest -= length - walked;
    }
    dots
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::RouteSegment;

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
    fn versteckt_den_anderen_raum() {
        let names = vec!["001".to_string(), "002".to_string(), "A U101".to_string()];
        assert_eq!(room_choices(&names, "00", "001"), vec!["002".to_string()]);
        assert_eq!(room_choices(&names, "", "A U101").len(), 2);
    }
    // Eine Route: zwei Punkte im EG, dann zwei im UG1.
    fn sample_route() -> RouteResponse {
        RouteResponse {
            segments: vec![
                RouteSegment {
                    floor: 0,
                    points: vec![(10, 10), (20, 10)],
                },
                RouteSegment {
                    floor: -2,
                    points: vec![(30, 30), (40, 40)],
                },
            ],
            total_cost: 50,
        }
    }

    #[test]
    fn markiert_start_und_ziel() {
        let markers = route_markers(Some(&sample_route()));
        assert_eq!(markers.len(), 2);
        assert_eq!((markers[0].floor, markers[0].x, markers[0].y), (0, 10, 10));
        assert_eq!((markers[1].floor, markers[1].x, markers[1].y), (-2, 40, 40));
        assert!(route_markers(None).is_empty());
    }

    #[test]
    fn punkte_im_gleichen_abstand() {
        let dots = dots_along(&[(0, 0), (100, 0)], 25.0);
        assert_eq!(
            dots,
            vec![
                (0.0, 0.0),
                (25.0, 0.0),
                (50.0, 0.0),
                (75.0, 0.0),
                (100.0, 0.0)
            ]
        );
    }

    #[test]
    fn punkte_auch_um_die_ecke() {
        // 30 nach rechts, dann 40 nach unten: der zweite Punkt liegt nach 50 auf dem zweiten Stück.
        let dots = dots_along(&[(0, 0), (30, 0), (30, 40)], 50.0);
        assert_eq!(dots, vec![(0.0, 0.0), (30.0, 20.0)]);
        assert!(dots_along(&[], 10.0).is_empty());
    }
    #[test]
    fn bildschirm_pixel_in_kartenpixel() {
        assert_eq!(screen_px(8.0, 1.0), 8.0);
        assert_eq!(screen_px(8.0, 0.5), 16.0);
        // Zoom 0 darf nicht durch 0 teilen.
        assert!(screen_px(8.0, 0.0).is_finite());
    }
}
