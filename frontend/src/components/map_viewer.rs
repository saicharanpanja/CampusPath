use crate::components::map_overlay::MapOverlay;
use crate::route::Marker;
use crate::types::{FloorInfo, RouteResponse, Viewport};
use leptos::ev::{PointerEvent, WheelEvent};
use leptos::html::Div;
use leptos::prelude::*;

/// Zeigt die Karte eines Stockwerks: unten das Bild, darüber eine gleich große SVG-Ebene.
/// Mit der Maus ziehen = verschieben, Mausrad = zoomen.
#[component]
pub fn MapViewer(
    floor: FloorInfo,
    viewport: RwSignal<Viewport>,
    route: Signal<Option<RouteResponse>>,
    markers: Signal<Vec<Marker>>,
    view_size: RwSignal<(f64, f64)>,
) -> impl IntoView {
    let (w, h) = (floor.width, floor.height);
    let zoom = Signal::derive(move || viewport.get().zoom);
    let container = NodeRef::<Div>::new();
    // Letzte Mausposition beim Ziehen (None = gerade wird nicht gezogen).
    let drag = StoredValue::new(None::<(f64, f64)>);

    // Die ganze Karte mittig in den sichtbaren Bereich einpassen.
    let fit = move || {
        if let Some(el) = container.get_untracked() {
            let (vw, vh) = (el.client_width() as f64, el.client_height() as f64);
            view_size.set((vw, vh));
            viewport.set(Viewport::fit(w as f64, h as f64, vw, vh));
        }
    };

    // Sobald der Bereich auf der Seite ist (neues Gebäude oder Stockwerk): Karte einpassen.
    Effect::new(move |_| {
        if container.get().is_some() {
            fit();
        }
    });

    // Fenstergröße geändert (auch Vollbild an/aus): neu einpassen.
    let resize = window_event_listener(leptos::ev::resize, move |_| fit());
    on_cleanup(move || resize.remove());

    let on_down = move |ev: PointerEvent| {
        drag.set_value(Some((ev.client_x() as f64, ev.client_y() as f64)));
    };
    let on_move = move |ev: PointerEvent| {
        if let Some((last_x, last_y)) = drag.get_value() {
            let (x, y) = (ev.client_x() as f64, ev.client_y() as f64);
            viewport.update(|v| v.pan_by(x - last_x, y - last_y));
            drag.set_value(Some((x, y)));
        }
    };
    let on_up = move |_: PointerEvent| drag.set_value(None);
    let on_wheel = move |ev: WheelEvent| {
        ev.prevent_default();
        if let Some(el) = container.get() {
            // Mausposition relativ zur linken oberen Ecke des Kartenbereichs.
            let rect = el.get_bounding_client_rect();
            let cx = ev.client_x() as f64 - rect.left();
            let cy = ev.client_y() as f64 - rect.top();
            let factor = if ev.delta_y() < 0.0 { 1.15 } else { 1.0 / 1.15 };
            viewport.update(|v| v.zoom_at(factor, cx, cy));
        }
    };

    // Bild und SVG werden gemeinsam verschoben und vergrößert.
    let layer_style = move || {
        let v = viewport.get();
        format!(
            "width: {w}px; height: {h}px; transform: translate({}px, {}px) scale({});",
            v.pan_x, v.pan_y, v.zoom
        )
    };

    view! {
        <div
            class="map-viewer"
            node_ref=container
            on:pointerdown=on_down
            on:pointermove=on_move
            on:pointerup=on_up
            on:pointerleave=on_up
            on:wheel=on_wheel
        >
            <div class="map-layer" style=layer_style>
                <img class="map-image" src=floor.map alt=floor.label width=w height=h draggable="false" />
                <svg class="map-overlay" viewBox=format!("0 0 {w} {h}") width=w height=h>
                    <MapOverlay floor=floor.floor route=route markers=markers zoom=zoom />
                </svg>
            </div>
        </div>
    }
}
