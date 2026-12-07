//! What a publication writes into the index (`extension.json`, turned into an
//! index entry by `scripts/pack.mjs`) says the same as the code: the id and name
//! of `manifest()`, the hooks `#[extension]` declares at the handshake, the
//! Version de contrat of the kit it is built with, what it adds, and a README
//! that exists.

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
    // The path is relative to the extension's folder.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(readme);
    assert!(path.is_file(), "{} does not exist", path.display());
}

/// What the index says canvas adds, from which PDO writes the powers shown
/// before an install: its screens, its command, its web addresses, and nothing
/// it does not add.
#[test]
fn what_canvas_adds_is_what_the_code_adds() {
    let canvas = Canvas::new();
    let adds = &published()["adds"];
    let screens: Vec<String> = canvas
        .ui()
        .expect("canvas has a screen")
        .catalogue()
        .into_iter()
        .map(|contribution| contribution.label)
        .collect();
    assert_eq!(adds["screens"], serde_json::json!(screens));
    assert!(canvas.cli().is_some());
    assert_eq!(adds["commands"], serde_json::json!(["canvas"]));
    assert!(canvas.routes().is_some());
    assert_eq!(adds["web_addresses"], serde_json::json!(["/ext/canvas/"]));
    let known = [
        "screens",
        "settings_pages",
        "commands",
        "web_addresses",
        "skills",
    ];
    for key in adds.as_object().expect("adds is an object").keys() {
        assert!(
            known.contains(&key.as_str()),
            "{key} is not a kind PDO reads"
        );
    }
}

/// The free-text capabilities are gone: PDO writes the powers itself.
#[test]
fn extension_json_has_no_capabilities_field() {
    assert!(published().get("capabilities").is_none());
}
