use crate::app::BuildingContext;
use crate::components::room_search_input::RoomSearchInput;
use crate::route::route_href;
use leptos::prelude::*;
use leptos_router::components::A;

/// Seitenleiste auf `/:id/route`: Start, Ziel, Tauschen, barrierefrei und das Ergebnis.
/// Alles steht in der Adresse. Jede Änderung ist ein Link auf eine neue Adresse,
/// deshalb funktionieren Zurück/Vor im Browser und Neuladen.
#[component]
pub fn Navigation() -> impl IntoView {
    let ctx = expect_context::<BuildingContext>();
    let (id, from, to, barrier_free) = (ctx.building_id, ctx.from, ctx.to, ctx.barrier_free);

    // Alle Raumnamen des Gebäudes.
    let room_names = Signal::derive(move || match ctx.building.get() {
        Some(Ok(data)) => data.rooms,
        _ => Vec::new(),
    });
    let building_name = move || match ctx.building.get() {
        Some(Ok(data)) => data.title,
        _ => id.get(),
    };

    // Adressen für die Suchfelder, den Tausch-Button und den Barrierefrei-Schalter.
    let pick_from = Callback::new(move |name: String| {
        route_href(&id.get(), &name, &to.get(), barrier_free.get())
    });
    let pick_to = Callback::new(move |name: String| {
        route_href(&id.get(), &from.get(), &name, barrier_free.get())
    });
    let swapped = move || route_href(&id.get(), &to.get(), &from.get(), barrier_free.get());
    let toggled = move || route_href(&id.get(), &from.get(), &to.get(), !barrier_free.get());

    let is_error = move || matches!(ctx.route.get(), Some(Some(Err(_))));
    let is_loading = move || {
        !from.get().trim().is_empty()
            && !to.get().trim().is_empty()
            && matches!(ctx.route.get(), None | Some(None))
    };

    // Was unter den Feldern steht.
    let result = move || {
        if from.get().trim().is_empty() || to.get().trim().is_empty() {
            return "Bitte Start und Ziel wählen.".to_string();
        }
        match ctx.route.get() {
            None | Some(None) => "Route wird berechnet …".to_string(),
            Some(Some(Err(err))) => route_error_message(&err, barrier_free.get()),
            Some(Some(Ok(route))) => format!("Weg-Kosten: {}", route.total_cost),
        }
    };

    view! {
        <A href=move || format!("/{}", id.get()) attr:class="back-button">
            "← Zurück zu den Räumen"
        </A>
        <h2>{building_name}</h2>
        <div class="nav-fields">
            <div class="nav-inputs">
                <RoomSearchInput placeholder="Start wählen …" value=from other=to rooms=room_names href_for=pick_from />
                <RoomSearchInput placeholder="Ziel wählen …" value=to other=from rooms=room_names href_for=pick_to />
            </div>
            <A href=swapped attr:class="swap-button" attr:title="Start und Ziel tauschen">
                "⇅"
            </A>
        </div>
        <A href=toggled attr:class=move || if barrier_free.get() { "barrier-free on" } else { "barrier-free" }>
            {move || if barrier_free.get() { "☑ Barrierefrei" } else { "☐ Barrierefrei" }}
        </A>
        <p class="route-result" class:error=is_error class:loading=is_loading>{result}</p>
    }
}

fn route_error_message(err: &str, barrier_free: bool) -> String {
    if err.starts_with("HTTP 400") {
        "Ungültiger Start- oder Zielraum.".to_string()
    } else if err.starts_with("HTTP 404") {
        if barrier_free {
            "Kein barrierefreier Weg zwischen Start und Ziel gefunden.".to_string()
        } else {
            "Kein Weg zwischen Start und Ziel gefunden.".to_string()
        }
    } else {
        format!("Route konnte nicht geladen werden ({err}).")
    }
}
