use crate::components::floor_toggle::FloorToggle;
use crate::components::map_viewer::MapViewer;
use frontend::types::{FloorInfo, Viewport};
use leptos::prelude::*;

/// Der Kartenbereich eines Gebäudes.
/// Die Stockwerke (`floors`) bekommt er aus `BuildingView` (vom Server).
#[component]
pub fn MapPanel(floors: Signal<Vec<FloorInfo>>) -> impl IntoView {
    // Kartenausschnitt (Verschiebung und Zoom).
    let viewport = RwSignal::new(Viewport::default());
    // Welches Stockwerk ist offen? Vorerst startet es fest im Erdgeschoss.
    let active_floor = RwSignal::new(Some(0_i8));

    // Die Karte des aktiven Stockwerks (falls es eine gibt).
    let map = move || {
        let floor = active_floor.get()?;
        floors.get().into_iter().find(|f| f.floor == floor)
    };

    view! {
        {move || match map() {
            Some(floor) => view! { <MapViewer floor=floor viewport=viewport /> }.into_any(),
            None => view! { <p>"Für dieses Gebäude gibt es noch keine Karte."</p> }.into_any(),
        }}
        <FloorToggle floors=floors active_floor=active_floor />
    }
}
