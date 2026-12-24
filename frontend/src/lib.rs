pub mod api;
pub mod app;
pub mod components;
pub mod floors;
pub mod route;
pub mod search;
pub mod types;
pub mod viewport;

use wasm_bindgen::prelude::wasm_bindgen;

/// Startpunkt im Browser: wird automatisch aufgerufen, sobald die WASM-Datei geladen ist.
#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
