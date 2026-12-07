use frontend::api::{fetch_building, fetch_buildings};
use frontend::sample_data::{sample_buildings, sample_rooms};
use frontend::search::filter_by_query;
use frontend::types::{BuildingResponse, BuildingSummary};
use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::hooks::use_params_map;
use leptos_router::path;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

/// Die ganze Seite
#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| view! { <NotFoundView /> }>
                <Route path=path!("/") view=HomeView />
                <Route path=path!("/:id") view=BuildingView />
            </Routes>
        </Router>
    }
}

/// `/` — Gebäudeliste im sidebar.
#[component]
fn HomeView() -> impl IntoView {
    let buildings = LocalResource::new(|| async move { fetch_buildings().await });

    view! {
        <div class="app">
            <aside class="sidebar">
                <h1>"CampusPath"</h1>
                <BuildingList buildings=buildings />
            </aside>
            <main class="map-area">
                <p>"Bitte ein Gebäude auswählen."</p>
            </main>
        </div>
    }
}

/// `/:id` — Raumliste, Karten, Floortoggle.
#[component]
fn BuildingView() -> impl IntoView {
    let params = use_params_map();
    let building_id = Memo::new(move |_| params.read().get("id").unwrap_or_default());

    // Lädt neu, sobald sich `:id` in der URL ändert.
    let building = LocalResource::new(move || {
        let id = building_id.get();
        async move { fetch_building(&id).await }
    });

    view! {
        <div class="app">
            <aside class="sidebar">
                <h1>"CampusPath"</h1>
                <RoomList building_id=building_id building=building />
            </aside>
            <main class="map-area">
                // `FloorToggle` und `MapViewer` mithilfe `building`.
                <p>"Karte kommt hier hin"</p>
            </main>
        </div>
    }
}

/// Fallback view for unknown URLs.
#[component]
fn NotFoundView() -> impl IntoView {
    view! {
        <div class="app">
            <aside class="sidebar">
                <h1>"CampusPath"</h1>
                <p class="error">"Seite nicht gefunden."</p>
                <A href="/" attr:class="back-button">
                    "← Zurück zu den Gebäuden"
                </A>
            </aside>
            <main class="map-area">
                <p>"Seite nicht gefunden."</p>
            </main>
        </div>
    }
}

/// Building list (wired to live `buildings` data in step 4).
#[component]
fn BuildingList(
    #[allow(unused_variables)] buildings: LocalResource<Result<Vec<BuildingSummary>, String>>,
) -> impl IntoView {
    let sample = sample_buildings();
    let query = RwSignal::new(String::new());

    let filtered = move || filter_by_query(&sample, &query.get(), |b| b.name.as_str());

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
                    let href = format!("/{}", b.id);
                    view! {
                        <li>
                            <A href=href attr:class="item-button">
                                {b.name}
                            </A>
                        </li>
                    }
                }
            />
        </ul>
    }
}

/// Room list for a building (wired to live `building` data in step 4).
#[component]
fn RoomList(
    building_id: Memo<String>,
    #[allow(unused_variables)] building: LocalResource<Result<BuildingResponse, String>>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());

    let rooms = move || sample_rooms(&building_id.get());
    let building_name = move || {
        let id = building_id.get();
        sample_buildings()
            .into_iter()
            .find(|b| b.id == id)
            .map(|b| b.name)
            .unwrap_or(id)
    };

    let filtered = move || filter_by_query(&rooms(), &query.get(), |r| r.name.as_str());

    view! {
        <A href="/" attr:class="back-button">
            "← Zurück zu den Gebäuden"
        </A>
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
