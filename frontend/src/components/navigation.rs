use crate::BuildingContext;
use leptos::prelude::*;
use leptos_router::components::A;

/// Seitenleiste auf `/:id/route`. Vorerst ein Platzhalter, in Aufgabe 3 kommt hier die Navigation hin.
#[component]
pub fn Navigation() -> impl IntoView {
    let ctx = expect_context::<BuildingContext>();
    let id = ctx.building_id;

    view! {
        <A href=move || format!("/{}", id.get()) attr:class="back-button">
            "← Zurück zu den Räumen"
        </A>
        <p>"Hier kommt in Aufgabe 3 die Navigation hin."</p>
    }
}
