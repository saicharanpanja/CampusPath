use frontend::types::FloorInfo;
use leptos::prelude::*;

/// Buttons zum Wechseln des Stockwerks (z. B. OG1, EG, UG1), oberstes Stockwerk oben.
#[component]
pub fn FloorToggle(
    floors: Signal<Vec<FloorInfo>>,
    active_floor: RwSignal<Option<i8>>,
    route_floors: Memo<Vec<i8>>,
) -> impl IntoView {
    let sorted = move || {
        let mut list = floors.get();
        list.sort_by_key(|f| std::cmp::Reverse(f.floor));
        list
    };

    view! {
        <div class="floor-toggle">
            <For
                each=sorted
                key=|f| f.floor
                children=move |f| {
                    let number = f.floor;
                    view! {
                        <button
                            class="floor-button"
                            class:active=move || active_floor.get() == Some(number)
                            class:has-route=move || route_floors.with(|rf| rf.contains(&number))
                            on:click=move |_| active_floor.set(Some(number))
                        >
                            {f.label}
                        </button>
                    }
                }
            />
        </div>
    }
}
