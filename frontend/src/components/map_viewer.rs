use frontend::types::FloorInfo;
use leptos::prelude::*;

/// Zeigt die Karte eines Stockwerks: unten das Bild, darüber eine gleich große SVG-Ebene.
#[component]
pub fn MapViewer(floor: FloorInfo) -> impl IntoView {
    let (w, h) = (floor.width, floor.height);

    view! {
        <div class="map-viewer">
            <div class="map-layer" style="width: 100%;">
                <img
                    class="map-image"
                    src=floor.map
                    alt=floor.label
                    width=w
                    height=h
                    draggable="false"
                    style="width: 100%; height: auto;"
                />
                <svg class="map-overlay" viewBox=format!("0 0 {w} {h}") style="width: 100%; height: 100%;">
                    // Rahmen um die ganze Karte: zeigt, dass SVG und Bild genau übereinanderliegen.
                    <rect x="0" y="0" width=w height=h fill="none" stroke="#2680c2" stroke-width="12" />
                </svg>
            </div>
        </div>
    }
}
