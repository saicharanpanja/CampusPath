use crate::api::{fetch_building, fetch_buildings, fetch_route};
use crate::components::map_panel::MapPanel;
use crate::components::navigation::Navigation;
use crate::search::{filter_by_query, no_results};
use crate::types::{BuildingResponse, BuildingSummary, RouteResponse};
use leptos::prelude::*;
use leptos_router::components::{A, Outlet, ParentRoute, Route, Router, Routes};
use leptos_router::hooks::{use_params_map, use_query_map};
use leptos_router::path;

/// Die ganze Seite
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| view! { <NotFoundView /> }>
                <Route path=path!("/") view=HomeView />
                // `/:id` und `/:id/route` teilen sich BuildingView (Karte bleibt stehen),
                // nur die Seitenleiste (`Outlet`) wechselt.
                <ParentRoute path=path!("/:id") view=BuildingView>
                    <Route path=path!("") view=RoomsView />
                    <Route path=path!("route") view=Navigation />
                </ParentRoute>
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
                <footer class="sidebar-footer">"CampusPath · v0.1"</footer>
            </aside>
            <main class="map-area">
                <div class="welcome">
                    <p class="welcome-quote">"„Finde deinen Weg über den Campus – Raum für Raum.“"</p>
                    <p>"Bitte links ein Gebäude auswählen."</p>
                </div>
            </main>
        </div>
    }
}

/// Was `/:id` und `/:id/route` gemeinsam brauchen.
/// BuildingView legt es mit `provide_context` ab, die Seitenleisten und MapPanel holen es mit `expect_context`.
#[derive(Clone, Copy)]
pub struct BuildingContext {
    pub building_id: Memo<String>,
    pub building: LocalResource<Result<BuildingResponse, String>>,
    pub default_start: Memo<Option<String>>,
    pub from: Memo<String>,
    pub to: Memo<String>,
    pub barrier_free: Memo<bool>,
    pub route: LocalResource<Option<Result<RouteResponse, String>>>,
}

/// `/:id` — Raumliste, Karten, Floortoggle.
#[component]
fn BuildingView() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();

    let building_id = Memo::new(move |_| params.read().get("id").unwrap_or_default());

    // Lädt neu, sobald sich `:id` in der URL ändert.
    let building = LocalResource::new(move || {
        let id = building_id.get();
        async move { fetch_building(&id).await }
    });

    let default_start = Memo::new(move |_| {
        building.get().and_then(Result::ok).and_then(|b| {
            let s = b.default_start.trim();
            if !s.is_empty() && b.rooms.iter().any(|r| r == s) {
                Some(b.default_start)
            } else {
                None
            }
        })
    });

    // Start, Ziel und barrierefrei aus der Adresse (mit `default_start` als Fallback für `from`).
    let from = Memo::new(move |_| {
        query
            .read()
            .get("from")
            .filter(|s| !s.trim().is_empty())
            .or_else(|| default_start.get())
            .unwrap_or_default()
    });
    let to = Memo::new(move |_| query.read().get("to").unwrap_or_default());
    let barrier_free = Memo::new(move |_| {
        matches!(
            query.read().get("barrier_free").as_deref(),
            Some("true" | "1")
        )
    });

    let route = LocalResource::new(move || {
        let id = building_id.get();
        let from_val = from.get();
        let to_val = to.get();
        let bf = barrier_free.get();

        async move {
            if !id.is_empty() && !from_val.trim().is_empty() && !to_val.trim().is_empty() {
                Some(fetch_route(&id, &from_val, &to_val, bf).await)
            } else {
                None
            }
        }
    });

    provide_context(BuildingContext {
        building_id,
        building,
        default_start,
        from,
        to,
        barrier_free,
        route,
    });

    // Die Stockwerke aus den geladenen Gebäudedaten (leer, solange nichts da ist).
    let floors = Signal::derive(move || match building.get() {
        Some(Ok(data)) => data.floors,
        _ => Vec::new(),
    });

    view! {
        <div class="app">
            <aside class="sidebar">
                <h1>"CampusPath"</h1>
                <Outlet />
            </aside>
            <main class="map-area">
                <MapPanel floors=floors />
            </main>
        </div>
    }
}

/// `/:id` — die Raumliste in der Seitenleiste.
#[component]
fn RoomsView() -> impl IntoView {
    let ctx = expect_context::<BuildingContext>();
    view! {
        <RoomList
            building_id=ctx.building_id
            building=ctx.building
            default_start=ctx.default_start
        />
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

/// Gebäudeliste aus Live-Daten zeigen.
#[component]
fn BuildingList(buildings: LocalResource<Result<Vec<BuildingSummary>, String>>) -> impl IntoView {
    let query = RwSignal::new(String::new());

    // Gebäude, die zur Suche passen.
    let matches = move || {
        buildings
            .get()
            .and_then(Result::ok)
            .map(|list| filter_by_query(&list, &query.get(), |b| b.title.as_str()))
            .unwrap_or_default()
    };

    view! {
        {move || match buildings.get() {
            None => view! { <p class="status">"Gebäude werden geladen …"</p> }.into_any(),
            Some(Err(err)) => {
                view! { <p class="error">{format!("Gebäude konnten nicht geladen werden: {err}")}</p> }
                    .into_any()
            }
            Some(Ok(_)) => view! {
                <input
                    class="search-input"
                    type="search"
                    placeholder="Gebäude suchen …"
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
                <ul class="item-list">
                    <For
                        each=matches
                        key=|b| b.id.clone()
                        children=move |b| {
                            let href = format!("/{}", b.id);
                            view! {
                                <li>
                                    <A href=href attr:class="item-button">
                                        {b.title}
                                    </A>
                                </li>
                            }
                        }
                    />
                </ul>
                <Show when=move || matches().is_empty()>
                    <p class="status">{move || no_results(&query.get())}</p>
                </Show>
            }
            .into_any(),
        }}
    }
}

/// Raumliste aus Live-Daten zeigen.
#[component]
fn RoomList(
    building_id: Memo<String>,
    building: LocalResource<Result<BuildingResponse, String>>,
    default_start: Memo<Option<String>>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());

    let building_name = move || match building.get() {
        Some(Ok(data)) => data.title,
        _ => building_id.get(),
    };

    // Räume, die zur Suche passen.
    let matches = move || {
        building
            .get()
            .and_then(Result::ok)
            .map(|data| filter_by_query(&data.rooms, &query.get(), |r| r.as_str()))
            .unwrap_or_default()
    };

    view! {
        <A href="/" attr:class="back-button">
            "← Zurück zu den Gebäuden"
        </A>
        <h2>{building_name}</h2>
        {move || match building.get() {
            None => view! { <p class="status">"Räume werden geladen …"</p> }.into_any(),
            Some(Err(err)) => {
                view! { <p class="error">{format!("Gebäude konnte nicht geladen werden: {err}")}</p> }
                    .into_any()
            }
            Some(Ok(_)) => view! {
                <input
                    class="search-input"
                    type="search"
                    placeholder="Raum suchen, z. B. U101 …"
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
                <ul class="item-list">
                    <For
                        each=matches
                        key=|r| r.clone()
                        children=move |r| {
                            let to = r.clone();
                            let href = move || {
                                let id = building_id.get();
                                match default_start.get() {
                                    Some(from) => format!(
                                        "/{}/route?from={}&to={}",
                                        urlencoding::encode(&id),
                                        urlencoding::encode(&from),
                                        urlencoding::encode(&to),
                                    ),
                                    None => format!(
                                        "/{}/route?to={}",
                                        urlencoding::encode(&id),
                                        urlencoding::encode(&to),
                                    ),
                                }
                            };
                            view! {
                                <li>
                                    <A href=href attr:class="item-button">
                                        {r}
                                    </A>
                                </li>
                            }
                        }
                    />
                </ul>
                <Show when=move || matches().is_empty()>
                    <p class="status">{move || no_results(&query.get())}</p>
                </Show>
            }
            .into_any(),
        }}
    }
}
