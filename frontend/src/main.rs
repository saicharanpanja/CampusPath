use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

/// Die ganze Seite: Sidebar links, Kartenbereich rechts.
#[component]
fn App() -> impl IntoView {
    view! {
        <div class="app">
            <aside class="sidebar">
                <h1>"CampusPath"</h1>
            </aside>
            <main class="map-area">
                <p>"Karte kommt hier hin"</p>
            </main>
        </div>
    }
}
