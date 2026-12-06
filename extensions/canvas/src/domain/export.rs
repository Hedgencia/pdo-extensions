//! A Canvas as a `.excalidraw` file: the JSON Excalidraw writes when it saves
//! a scene to disk (`serializeAsJSON`), which its « Open » reads back.

use base64::Engine;
use pdo_extension_kit::serde_json::{json, Map, Value};

use super::scene::DEFAULT_BACKGROUND;
use super::FileMeta;

/// The `source` the file names: the application that wrote it.
pub const SOURCE: &str = "pdo-canvas";

/// The `.excalidraw` file of a scene: its Elements (deleted ones left out),
/// its background, and the images its Elements show, inlined.
pub fn excalidraw_file(
    elements: &[Value],
    background: Option<&str>,
    files: &[(FileMeta, Vec<u8>)],
) -> Value {
    let elements: Vec<&Value> = elements
        .iter()
        .filter(|e| !e["isDeleted"].as_bool().unwrap_or(false))
        .collect();
    let used: Vec<&str> = elements
        .iter()
        .filter_map(|e| e["fileId"].as_str())
        .collect();
    let mut inlined = Map::new();
    for (meta, bytes) in files.iter().filter(|(m, _)| used.contains(&m.id.as_str())) {
        let data = base64::engine::general_purpose::STANDARD.encode(bytes);
        inlined.insert(
            meta.id.clone(),
            json!({
                "mimeType": meta.mime_type,
                "id": meta.id,
                "dataURL": format!("data:{};base64,{data}", meta.mime_type),
                "created": meta.created,
            }),
        );
    }
    json!({
        "type": "excalidraw",
        "version": 2,
        "source": SOURCE,
        "elements": elements,
        "appState": {
            "gridSize": 20,
            "viewBackgroundColor": background.unwrap_or(DEFAULT_BACKGROUND),
        },
        "files": inlined,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_holds_the_live_elements_and_the_images_they_show() {
        let elements = [
            json!({ "id": "r1", "type": "rectangle", "isDeleted": false }),
            json!({ "id": "gone", "type": "text", "isDeleted": true }),
            json!({ "id": "i1", "type": "image", "fileId": "f1", "isDeleted": false }),
            json!({ "id": "i2", "type": "image", "fileId": "f2", "isDeleted": true }),
        ];
        let meta = |id: &str| FileMeta {
            id: id.into(),
            mime_type: "image/png".into(),
            created: 7,
        };
        let files = [(meta("f1"), vec![1, 2, 3]), (meta("f2"), vec![4])];
        let file = excalidraw_file(&elements, Some("#fff9db"), &files);
        assert_eq!(file["type"], "excalidraw");
        assert_eq!(file["version"], 2);
        let ids: Vec<&str> = file["elements"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["r1", "i1"]);
        assert_eq!(file["appState"]["viewBackgroundColor"], "#fff9db");
        assert_eq!(
            file["files"],
            json!({ "f1": {
                "mimeType": "image/png", "id": "f1",
                "dataURL": "data:image/png;base64,AQID", "created": 7,
            }})
        );
        let empty = excalidraw_file(&[], None, &[]);
        assert_eq!(empty["appState"]["viewBackgroundColor"], "#ffffff");
    }
}
