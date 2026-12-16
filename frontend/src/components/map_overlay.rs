use frontend::route::Marker;
use frontend::route::dots_along;
use frontend::types::RouteResponse;
use leptos::prelude::*;

/// LMU-Grün für die Route, Rot für Start, Ziel und Türen.
const ROUTE_GREEN: &str = "#00883A";
const MARKER_RED: &str = "#D93025";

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
    // Punkte der Route auf diesem Stockwerk, etwa alle 14 Bildschirm-Pixel einer.
    let dots = move || {
        let spacing = 14.0 / zoom.get();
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
                let (r, w) = (4.0 / zoom.get(), 1.5 / zoom.get());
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
                let (r, w) = (8.0 / zoom.get(), 3.0 / zoom.get());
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
