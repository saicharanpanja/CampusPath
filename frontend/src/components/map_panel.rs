use crate::components::floor_toggle::FloorToggle;
use crate::components::map_viewer::MapViewer;
use frontend::floors::default_floor;
use frontend::types::{FloorInfo, Viewport};
use leptos::prelude::*;

/// Der Kartenbereich eines Gebäudes.
/// Die Stockwerke (`floors`) bekommt er aus `BuildingView` (vom Server).
#[component]
pub fn MapPanel(floors: Signal<Vec<FloorInfo>>) -> impl IntoView {
    // Kartenausschnitt (Verschiebung und Zoom).
    let viewport = RwSignal::new(Viewport::default());
    // Welches Stockwerk ist offen? None = (noch) keins.
    let active_floor = RwSignal::new(None::<i8>);

    // Immer wenn neue Stockwerke ankommen (anderes Gebäude, Daten geladen):
    // mit dem Erdgeschoss starten.
    Effect::new(move |_| active_floor.set(default_floor(&floors.get())));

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
        // Die Buttons nur zeigen, wenn ein Stockwerk offen ist.
        <Show when=move || active_floor.get().is_some()>
            <FloorToggle floors=floors active_floor=active_floor />
        </Show>
    }
}
