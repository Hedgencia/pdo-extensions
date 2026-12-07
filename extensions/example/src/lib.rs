//! The example extension: one hook (`on_event`), one route (`/ext/example/hello`)
//! and one screen (a page in the top bar).
//!
//! It is a plain `Extension`. `main.rs` serves it as an installed extension; a
//! Distribution could equally pass `Example::default()` to its own `main_with`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use pdo_extension_kit::axum::extract::State;
use pdo_extension_kit::axum::http::header;
use pdo_extension_kit::axum::response::IntoResponse;
use pdo_extension_kit::axum::routing::get;
use pdo_extension_kit::axum::{Json, Router};
use pdo_extension_kit::{
    extension, Extension, Manifest, UiContribution, UiContributions, UiLocation,
};

/// The id names the extension's space: its routes live under `/ext/<ID>/` and
/// its data under `~/.pdo/extensions/<ID>/`. It must match `extension.json`.
pub const ID: &str = "example";
pub const NAME: &str = "Example";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The screen's bundle, built by `make ui` from `ui/src/index.jsx`.
const BUNDLE: &str = include_str!("../ui/dist/ui.js");

/// The major of React the bundle is built against: PDO never loads another.
const REACT_MAJOR: u32 = 19;

#[derive(Default)]
pub struct Example {
    events: Arc<AtomicU64>,
}

/// `#[extension]` declares at the handshake the hooks this block overrides
/// (`on_event`), so PDO sends it no other.
#[extension]
impl Extension for Example {
    fn manifest(&self) -> Manifest {
        Manifest::new(ID, NAME, VERSION)
    }

    /// The hook: PDO calls it for every event it publishes.
    fn on_event(&self, _event: &serde_json::Value) {
        self.events.fetch_add(1, Ordering::Relaxed);
    }

    /// The route, served under `/ext/example/` (the prefix is already stripped).
    fn routes(&self) -> Option<Router> {
        Some(
            Router::new()
                .route("/hello", get(hello))
                .route("/ui.js", get(bundle))
                .with_state(self.events.clone()),
        )
    }

    /// The screen: a page in the top bar, drawn by the bundle's `ExamplePage`.
    fn ui(&self) -> Option<UiContributions> {
        Some(
            UiContributions::bundle(format!("/ext/{ID}/ui.js"), REACT_MAJOR).contribute(
                UiContribution::page(UiLocation::TopbarEnd, "home", NAME, "ExamplePage"),
            ),
        )
    }
}

async fn hello(State(events): State<Arc<AtomicU64>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "message": "Hello from the example extension",
        "version": VERSION,
        "events_seen": events.load(Ordering::Relaxed),
    }))
}

async fn bundle() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/javascript")], BUNDLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declared() -> serde_json::Value {
        serde_json::from_str(include_str!("../extension.json")).unwrap()
    }

    /// `extension.json` is what a publication writes into the index: it must
    /// say what the code says.
    #[test]
    fn extension_json_matches_the_manifest() {
        let manifest = Example::default().manifest();
        assert_eq!(declared()["id"], manifest.id);
        assert_eq!(declared()["name"], manifest.name);
    }

    #[test]
    fn extension_json_lists_the_hooks_the_code_declares() {
        let hooks: Vec<&str> = Example::default()
            .hooks()
            .expect("#[extension] declares the hooks")
            .to_vec()
            .into_iter()
            .map(|hook| hook.name())
            .collect();
        assert_eq!(declared()["hooks"], serde_json::json!(hooks));
    }

    #[test]
    fn extension_json_is_built_for_the_contract_of_the_kit() {
        assert_eq!(
            declared()["contract"],
            pdo_extension_kit::CONTRACT_VERSION.to_string()
        );
    }

    /// The example is a starting point, never published: a tag of it fails.
    #[test]
    fn the_example_is_never_published() {
        assert_eq!(declared()["publish"], false);
    }

    #[test]
    fn the_manifest_carries_the_crate_version() {
        assert_eq!(Example::default().manifest().version, VERSION);
    }

    #[test]
    fn it_has_one_screen_and_one_route() {
        let example = Example::default();
        assert!(example.routes().is_some());
        let ui = example.ui().unwrap();
        assert_eq!(ui.bundle_url.as_deref(), Some("/ext/example/ui.js"));
        assert_eq!(ui.catalogue().len(), 1);
    }

    #[test]
    fn the_hook_counts_events() {
        let example = Example::default();
        example.on_event(&serde_json::json!({"kind": "run.created"}));
        example.on_event(&serde_json::json!({"kind": "run.done"}));
        assert_eq!(example.events.load(Ordering::Relaxed), 2);
    }
}
