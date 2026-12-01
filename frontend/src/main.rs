use frontend::sample_data::{sample_buildings, sample_rooms};
use frontend::search::filter_by_query;
use frontend::types::SidebarMode;
use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

/// Die ganze Seite: Sidebar links, Kartenbereich rechts.
#[component]
fn App() -> impl IntoView {
    // Welche Ansicht hat die Sidebar gerade? Am Anfang: Gebäudeliste.
    let mode = RwSignal::new(SidebarMode::Buildings);

    view! {
        <div class="app">
            <Sidebar mode=mode />
            <main class="map-area">
                <p>"Karte kommt hier hin"</p>
            </main>
        </div>
    }
}

/// Die Sidebar links: zeigt je nach `mode` die Gebäude- oder die Raumliste.
#[component]
fn Sidebar(mode: RwSignal<SidebarMode>) -> impl IntoView {
    view! {
        <aside class="sidebar">
            <h1>"CampusPath"</h1>
            {move || match mode.get() {
                SidebarMode::Buildings => view! { <BuildingList mode=mode /> }.into_any(),
                SidebarMode::Rooms { building_id } => {
                    view! { <RoomList mode=mode building_id=building_id /> }.into_any()
                }
            }}
        </aside>
    }
}

/// Ansicht 1: Gebäudeliste mit Live-Suche.
#[component]
fn BuildingList(mode: RwSignal<SidebarMode>) -> impl IntoView {
    let buildings = sample_buildings();
    let query = RwSignal::new(String::new());

    // Wird jedes Mal neu berechnet, wenn sich `query` ändert.
    let filtered = move || filter_by_query(&buildings, &query.get(), |b| b.name.as_str());

    view! {
        <h2>"Gebäude"</h2>
        <input
            class="search-input"
            type="search"
            placeholder="Gebäude suchen …"
            prop:value=move || query.get()
            on:input=move |ev| query.set(event_target_value(&ev))
        />
        <ul class="item-list">
            <For
                each=filtered
                key=|b| b.id.clone()
                children=move |b| {
                    let id = b.id.clone();
                    view! {
                        <li>
                            <button
                                class="item-button"
                                on:click=move |_| mode.set(SidebarMode::Rooms { building_id: id.clone() })
                            >
                                {b.name}
                            </button>
                        </li>
                    }
                }
            />
        </ul>
    }
}

/// Ansicht 2: Raumliste eines Gebäudes mit Live-Suche und Zurück-Button.
#[component]
fn RoomList(mode: RwSignal<SidebarMode>, building_id: String) -> impl IntoView {
    let rooms = sample_rooms(&building_id);
    let building_name = sample_buildings()
        .into_iter()
        .find(|b| b.id == building_id)
        .map(|b| b.name)
        .unwrap_or(building_id);
    let query = RwSignal::new(String::new());

    let filtered = move || filter_by_query(&rooms, &query.get(), |r| r.name.as_str());

    view! {
        <button class="back-button" on:click=move |_| mode.set(SidebarMode::Buildings)>
            "← Zurück zu den Gebäuden"
        </button>
        <h2>{building_name}</h2>
        <input
            class="search-input"
            type="search"
            placeholder="Raum suchen, z. B. U101 …"
            prop:value=move || query.get()
            on:input=move |ev| query.set(event_target_value(&ev))
        />
        <ul class="item-list">
            <For
                each=filtered
                key=|r| r.name.clone()
                children=move |r| {
                    view! {
                        <li class="item">{r.name}</li>
                    }
                }
            />
        </ul>
    }
}
