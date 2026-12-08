use crate::components::map_viewer::MapViewer;
use frontend::types::FloorInfo;
use leptos::prelude::*;

/// Der Kartenbereich eines Gebäudes.
/// Die Stockwerke (`floors`) bekommt er aus Sais `BuildingView` (vom Server).
#[component]
pub fn MapPanel(floors: Signal<Vec<FloorInfo>>) -> impl IntoView {
    // Vorerst fest: das Erdgeschoss (Stockwerk 0).
    let map = move || floors.get().into_iter().find(|f| f.floor == 0);

    view! {
        {move || match map() {
            Some(floor) => view! { <MapViewer floor=floor /> }.into_any(),
            None => view! { <p>"Für dieses Gebäude gibt es noch keine Karte."</p> }.into_any(),
        }}
    }
}
