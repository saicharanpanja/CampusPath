use crate::route::room_choices;
use crate::search::no_results;
use leptos::prelude::*;
use leptos_router::components::A;

/// Ein Suchfeld für einen Raum (Start oder Ziel).
/// Ein Klick ins Feld öffnet die Liste der Räume. Der Raum aus dem anderen Feld (`other`)
/// wird nicht angeboten. Jeder Eintrag ist ein Link: `href_for` baut die neue Adresse.
#[component]
pub fn RoomSearchInput(
    placeholder: &'static str,
    value: Memo<String>,
    other: Memo<String>,
    rooms: Signal<Vec<String>>,
    href_for: Callback<String, String>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let query = RwSignal::new(String::new());

    // Sobald ein Raum gewählt wurde (neue Adresse), die Liste wieder schließen.
    Effect::new(move |_| {
        value.track();
        open.set(false);
    });

    let choices = move || room_choices(&rooms.get(), &query.get(), &other.get());

    view! {
        <div class="room-search">
            <input
                class="search-input"
                type="search"
                placeholder=placeholder
                prop:value=move || if open.get() { query.get() } else { value.get() }
                on:focus=move |_| {
                    query.set(String::new());
                    open.set(true);
                }
                on:input=move |ev| query.set(event_target_value(&ev))
                on:blur=move |_| open.set(false)
            />
            <Show when=move || open.get()>
                // mousedown verhindern, damit das Feld beim Klick in die Liste nicht zugeht.
                <ul class="room-choices" on:mousedown=|ev| ev.prevent_default()>
                    <For
                        each=choices
                        key=|name| name.clone()
                        children=move |name| {
                            let href = href_for.run(name.clone());
                            view! {
                                <li>
                                    <A href=href attr:class="room-choice">
                                        {name}
                                    </A>
                                </li>
                            }
                        }
                    />
                    <Show when=move || choices().is_empty()>
                        <li class="room-empty">{move || no_results(&query.get())}</li>
                    </Show>
                </ul>
            </Show>
        </div>
    }
}
