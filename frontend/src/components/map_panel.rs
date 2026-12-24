use crate::app::BuildingContext;
use crate::components::floor_toggle::FloorToggle;
use crate::components::map_viewer::MapViewer;
use crate::floors::default_floor;
use crate::route::route_markers;
use crate::types::{FloorInfo, Viewport};
use leptos::prelude::*;

/// Der Kartenbereich eines Gebäudes.
/// Die Stockwerke (`floors`) bekommt er aus `BuildingView` (vom Server).
#[component]
pub fn MapPanel(floors: Signal<Vec<FloorInfo>>) -> impl IntoView {
    let ctx = expect_context::<BuildingContext>();

    // Kartenausschnitt (Verschiebung und Zoom).
    let viewport = RwSignal::new(Viewport::default());
    // Welches Stockwerk ist offen? None = (noch) keins.
    let active_floor = RwSignal::new(None::<i8>);

    // Größe des sichtbaren Kartenbereichs (für die Zoom-Buttons).
    let view_size = RwSignal::new((0.0, 0.0));

    // Zoom-Buttons: um die Mitte des Kartenbereichs zoomen.
    let zoom_by = move |factor: f64| {
        let (vw, vh) = view_size.get_untracked();
        viewport.update(|v| v.zoom_at(factor, vw / 2.0, vh / 2.0));
    };

    // Immer wenn neue Stockwerke ankommen (anderes Gebäude, Daten geladen):
    // mit dem Erdgeschoss starten — außer eine geladene Route gibt bereits ein Start-Stockwerk vor.
    Effect::new(move |_| {
        let current_floors = floors.get();
        if let Some(Some(Ok(route))) = ctx.route.get_untracked()
            && let Some(first) = route.segments.first()
            && current_floors.iter().any(|f| f.floor == first.floor)
        {
            active_floor.set(Some(first.floor));
            return;
        }
        active_floor.set(default_floor(&current_floors));
    });

    // Sobald eine Route geladen wird, automatisch auf das Start-Stockwerk (`segments[0].floor`) wechseln.
    Effect::new(move |_| {
        if let Some(Some(Ok(route))) = ctx.route.get()
            && let Some(first) = route.segments.first()
        {
            active_floor.set(Some(first.floor));
        }
    });

    // Alle Stockwerke der aktuellen Route (für Hervorhebung im FloorToggle).
    let route_floors = Memo::new(move |_| match ctx.route.get() {
        Some(Some(Ok(route))) => {
            let mut list = Vec::new();
            for seg in &route.segments {
                if !list.contains(&seg.floor) {
                    list.push(seg.floor);
                }
            }
            list
        }
        _ => Vec::new(),
    });

    // Die fertige Route (None, solange keine da ist) und ihre roten Markierungen.
    let route = Signal::derive(move || match ctx.route.get() {
        Some(Some(Ok(r))) => Some(r),
        _ => None,
    });
    let markers = Signal::derive(move || route_markers(route.get().as_ref()));

    // Die Karte des aktiven Stockwerks (falls es eine gibt).
    let map = move || {
        let floor = active_floor.get()?;
        floors.get().into_iter().find(|f| f.floor == floor)
    };

    view! {
        {move || match map() {
            Some(floor) => view! { <MapViewer floor=floor viewport=viewport route=route markers=markers view_size=view_size /> }.into_any(),
            None => match ctx.building.get() {
                None => view! { <p class="status">"Karte wird geladen …"</p> }.into_any(),
                Some(Err(_)) => view! { <p class="error">"Karte konnte nicht geladen werden."</p> }.into_any(),
                Some(Ok(_)) => view! { <p class="status">"Für dieses Gebäude gibt es noch keine Karte."</p> }.into_any(),
            },
        }}
        // Die Buttons nur zeigen, wenn ein Stockwerk offen ist.
        <Show when=move || active_floor.get().is_some()>
            <FloorToggle floors=floors active_floor=active_floor route_floors=route_floors />
            <div class="zoom-toggle">
                <button class="floor-button" title="Hineinzoomen" on:click=move |_| zoom_by(1.25)>"+"</button>
                <button class="floor-button" title="Herauszoomen" on:click=move |_| zoom_by(1.0 / 1.25)>"−"</button>
            </div>
        </Show>
    }
}
