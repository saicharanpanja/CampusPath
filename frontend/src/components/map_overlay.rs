use crate::route::Marker;
use crate::route::{dots_along, screen_px};
use crate::types::RouteResponse;
use leptos::prelude::*;

/// LMU-Grün für die Route, Rot für Start und Ziel.
const ROUTE_GREEN: &str = "#00883A";
const MARKER_RED: &str = "#D93025";

/// Größen in Bildschirm-Pixeln (bei jeder Zoomstufe gleich groß).
const DOT_RADIUS: f64 = 5.0;
const DOT_STROKE: f64 = 1.5;
const DOT_SPACING: f64 = 16.0;
const MARKER_RADIUS: f64 = 10.0;
const MARKER_STROKE: f64 = 3.0;

/// Zeichnet auf die SVG-Ebene des MapViewers: die Route als grüne Punkte
/// und rote Markierungen, jeweils nur für das Stockwerk `floor`.
/// Größen werden durch `zoom` geteilt, damit sie auf dem Bildschirm immer gleich groß sind.
#[component]
pub fn MapOverlay(
    floor: i8,
    route: Signal<Option<RouteResponse>>,
    markers: Signal<Vec<Marker>>,
    zoom: Signal<f64>,
) -> impl IntoView {
    // Punkte der Route auf diesem Stockwerk, alle DOT_SPACING Bildschirm-Pixel einer.
    let dots = move || {
        let spacing = screen_px(DOT_SPACING, zoom.get());
        match route.get() {
            Some(route) => route
                .segments
                .iter()
                .filter(|segment| segment.floor == floor)
                .flat_map(|segment| dots_along(&segment.points, spacing))
                .collect(),
            None => Vec::new(),
        }
    };

    view! {
        <g class="route-dots">
            {move || {
                let (r, w) = (screen_px(DOT_RADIUS, zoom.get()), screen_px(DOT_STROKE, zoom.get()));
                dots()
                    .into_iter()
                    .map(|(x, y)| {
                        view! { <circle cx=x cy=y r=r fill=ROUTE_GREEN stroke="white" stroke-width=w /> }
                    })
                    .collect_view()
            }}
        </g>
        <g class="route-markers">
            {move || {
                let (r, w) = (screen_px(MARKER_RADIUS, zoom.get()), screen_px(MARKER_STROKE, zoom.get()));
                markers
                    .get()
                    .into_iter()
                    .filter(|door| door.floor == floor)
                    .map(|door| {
                        view! {
                            <circle cx=door.x cy=door.y r=r fill=MARKER_RED stroke="white" stroke-width=w />
                        }
                    })
                    .collect_view()
            }}
        </g>
    }
}
