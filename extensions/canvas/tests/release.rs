//! What a Release publishes (`extension.json`, turned into the manifest by
//! `scripts/pack.mjs`) says the same as the code: the id and name of `manifest()`,
//! the hooks `#[extension]` declares at the handshake, the Version de contrat
//! of the kit it is built with, and a README that exists.

use pdo_ext_canvas::Canvas;
use pdo_extension_kit::serde_json::{self, Value};
use pdo_extension_kit::{Extension, CONTRACT_VERSION};

fn published() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/extension.json"))
        .expect("extension.json is next to Cargo.toml");
    serde_json::from_str(&text).expect("extension.json is JSON")
}

#[test]
fn the_release_names_the_extension_of_the_code() {
    let manifest = Canvas::new().manifest();
    let published = published();
    assert_eq!(published["id"], manifest.id.as_str());
    assert_eq!(published["name"], manifest.name.as_str());
}

#[test]
fn every_hook_canvas_implements_is_declared_and_published() {
    let declared: Vec<&str> = Canvas::new()
        .hooks()
        .expect("canvas declares its hooks (#[extension])")
        .to_vec()
        .into_iter()
        .map(|hook| hook.name())
        .collect();
    let published = published();
    let mut listed: Vec<&str> = published["hooks"]
        .as_array()
        .expect("hooks is a list")
        .iter()
        .map(|h| h.as_str().expect("a hook name"))
        .collect();
    listed.sort_unstable();
    let mut declared = declared;
    declared.sort_unstable();
    assert_eq!(listed, declared);
    // The hooks canvas overrides, and no other.
    assert_eq!(declared, ["on_event", "session_env", "session_preamble"]);
}

#[test]
fn the_release_is_built_for_the_contract_of_the_kit() {
    assert_eq!(published()["contract"], CONTRACT_VERSION.to_string());
}

#[test]
fn the_readme_the_release_names_exists() {
    let readme = published()["readme"].as_str().unwrap().to_string();
    // The path is relative to the repository, two folders up.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(readme);
    assert!(path.is_file(), "{} does not exist", path.display());
}

#[test]
fn the_capabilities_say_what_canvas_does() {
    let published = published();
    let capabilities: Vec<&str> = published["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    for needed in ["add screens", "serve routes", "read events"] {
        assert!(capabilities.contains(&needed), "{needed} is missing");
    }
    // It answers no Authorization and identifies nobody: it must not say so.
    assert!(!capabilities.iter().any(|c| c.contains("Authorization")));
}
