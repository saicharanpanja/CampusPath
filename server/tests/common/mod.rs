#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use server::state::{AppState, load_buildings};

use axum::body::Body;
use axum::http::{Request, StatusCode};

use http_body_util::BodyExt;
use image::{Rgb, RgbImage};
use serde_json::{Value, json};
use tower::ServiceExt;

static REAL_STATE: OnceLock<Arc<AppState>> = OnceLock::new();
static SYNTHETIC_STATE: OnceLock<Arc<AppState>> = OnceLock::new();

/// Loads the real `data/json` dataset once and reuses it across tests.
pub fn real_state() -> Arc<AppState> {
    REAL_STATE
        .get_or_init(|| {
            let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("server crate should live inside the workspace root");
            std::env::set_current_dir(workspace_root)
                .expect("failed to set working directory to workspace root");

            Arc::new(
                load_buildings("data/json").expect("failed to load real buildings from data/json"),
            )
        })
        .clone()
}

/// Builds a synthetic multi-floor dataset in a temp directory and loads it via `load_buildings`:
/// - `synth`:
///   - Floor 0 (`EG`) & Floor 2 (`OG1`) connected by stairs `T1` at `(22, 37)` and elevator `E1` at `(127, 37)`
///   - `R_START` at `(7, 37)` on `EG`, `R_GOAL` at `(22, 37)` on `OG1`
///   - `R_ISOLATED` at `(187, 37)` on `EG`, separated by a solid wall at `x = 146..=165`
/// - `stairs_only`:
///   - Same layout as `synth`, but with no elevator (so `barrier_free=true` between floors has no path)
pub fn synthetic_state() -> Arc<AppState> {
    SYNTHETIC_STATE
        .get_or_init(|| {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let base_dir = std::env::temp_dir().join(format!("campuspath_srv_test_{unique}"));
            fs::create_dir_all(&base_dir).expect("failed to create temp test dir");

            let mask_path = write_corridor_mask(&base_dir.join("corridor.png"));
            let mask_str = mask_path.to_string_lossy().into_owned();

            let synth_json = json!({
                "id": "synth",
                "building": "Synthetisches Testgebäude",
                "floors": [
                    {
                        "floor": 0,
                        "label": "EG",
                        "map": "/maps/synth_eg.webp",
                        "mask": mask_str,
                        "rooms": {
                            "R_START": [[7, 37]],
                            "R_ISOLATED": [[187, 37]]
                        },
                        "stairs": { "T1": [22, 37] },
                        "elevators": { "E1": [127, 37] }
                    },
                    {
                        "floor": 2,
                        "label": "OG1",
                        "map": "/maps/synth_og1.webp",
                        "mask": mask_str,
                        "rooms": {
                            "R_GOAL": [[22, 37]]
                        },
                        "stairs": { "T1": [22, 37] },
                        "elevators": { "E1": [127, 37] }
                    }
                ]
            });

            let stairs_only_json = json!({
                "id": "stairs_only",
                "building": "Nur Treppen Gebäude",
                "floors": [
                    {
                        "floor": 0,
                        "label": "EG",
                        "map": "/maps/stairs_eg.webp",
                        "mask": mask_str,
                        "rooms": { "R_START": [[7, 37]] },
                        "stairs": { "T1": [22, 37] },
                        "elevators": {}
                    },
                    {
                        "floor": 2,
                        "label": "OG1",
                        "map": "/maps/stairs_og1.webp",
                        "mask": mask_str,
                        "rooms": { "R_GOAL": [[22, 37]] },
                        "stairs": { "T1": [22, 37] },
                        "elevators": {}
                    }
                ]
            });

            fs::write(base_dir.join("synth.json"), synth_json.to_string()).unwrap();
            fs::write(
                base_dir.join("stairs_only.json"),
                stairs_only_json.to_string(),
            )
            .unwrap();

            Arc::new(
                load_buildings(&base_dir)
                    .expect("failed to load synthetic buildings from temp directory"),
            )
        })
        .clone()
}

/// Writes a 210x90 RGB mask with:
/// - Main corridor: x = 0..=145, y = 25..=50 (black = walkable)
/// - Wall gap:      x = 146..=165 (white = blocked)
/// - Island:        x = 166..=209, y = 25..=50 (black = walkable, disconnected)
fn write_corridor_mask(path: &Path) -> PathBuf {
    let img = RgbImage::from_fn(210, 90, |x, y| {
        let in_corridor_y = (25..=50).contains(&y);
        let in_main_x = x <= 145;
        let in_island_x = x >= 166;
        if in_corridor_y && (in_main_x || in_island_x) {
            Rgb([0, 0, 0])
        } else {
            Rgb([255, 255, 255])
        }
    });
    img.save(path).expect("failed to save test mask PNG");
    path.to_path_buf()
}

/// Sends a GET request to `server::app(state)` and returns `(StatusCode, JSON Value)`.
pub async fn get_json(state: Arc<AppState>, uri: &str) -> (StatusCode, Value) {
    let app = server::app(state);
    let response = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();

    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}
