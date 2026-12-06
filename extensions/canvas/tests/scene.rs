//! The scene of a Canvas at the HTTP seam: saved by the daemon Element by
//! Element (the higher version wins, then the lower nonce), with its stacking
//! order and its images, and read back as it was, after a restart too.

mod common;

use std::sync::Arc;

use common::{client, element, start, Client, FakeHost};
use pdo_extension_kit::axum::http::{Method, StatusCode};
use pdo_extension_kit::serde_json::{json, Value};

fn ids(scene: &Value) -> Vec<String> {
    scene["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn a_scene_reloads_identical_stacking_order_and_images_included() {
    let folder = tempfile::tempdir().unwrap();
    let host = Arc::new(FakeHost::default());
    let png: Vec<u8> = vec![0x89, b'P', b'N', b'G', 1, 2, 3];
    let id;
    let saved;
    {
        let (_, router) = start(folder.path(), host.clone());
        let api = Client::new(router);
        id = api.canvas("Sign-up", None).await;
        // A rectangle behind a text, arrived in the other order.
        let text = json!({
            "id": "t1", "type": "text", "text": "Sign-up funnel", "fontFamily": 5,
            "version": 4, "versionNonce": 11, "index": "a1", "isDeleted": false,
        });
        let image = json!({
            "id": "i1", "type": "image", "fileId": "f00d", "status": "saved",
            "version": 2, "versionNonce": 5, "index": "a2", "isDeleted": false,
        });
        let (status, outcome) = api
            .post(
                &format!("/ext/canvas/v1/canvases/{id}/scene"),
                json!({
                    "elements": [text, element("r1", "rectangle", 3, 9, "a0"), image],
                    "background": "#fff9db",
                }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{outcome}");
        assert_eq!(
            outcome,
            json!({ "applied": 3, "scene_version": 1, "stale": [] })
        );
        let (status, _, _) = api
            .raw(
                Method::PUT,
                &format!("/ext/canvas/v1/canvases/{id}/files/f00d"),
                Some("image/png"),
                png.clone(),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED);
        let (_, scene) = api
            .get(&format!("/ext/canvas/v1/canvases/{id}/scene"))
            .await;
        saved = scene;
    }
    assert_eq!(ids(&saved), ["r1", "t1", "i1"], "bottom first");
    assert_eq!(saved["background"], "#fff9db");
    assert_eq!(saved["elements"][1]["text"], "Sign-up funnel", "kept whole");
    assert_eq!(saved["files"][0]["id"], "f00d");
    assert_eq!(saved["files"][0]["mime_type"], "image/png");

    // The daemon restarts: the same scene, the same image.
    let (_, router) = start(folder.path(), host);
    let api = Client::new(router);
    let (_, reloaded) = api
        .get(&format!("/ext/canvas/v1/canvases/{id}/scene"))
        .await;
    assert_eq!(reloaded, saved);
    let (status, bytes, content_type) = api
        .raw(
            Method::GET,
            &format!("/ext/canvas/v1/canvases/{id}/files/f00d"),
            None,
            Vec::new(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, png);
    assert_eq!(content_type.as_deref(), Some("image/png"));
}

#[tokio::test]
async fn an_uploaded_svg_never_runs_as_a_page() {
    use pdo_extension_kit::axum::body::{to_bytes, Body};
    use pdo_extension_kit::axum::http::Request;
    use tower::ServiceExt;

    let folder = tempfile::tempdir().unwrap();
    let (api, _) = client(folder.path());
    let id = api.canvas("Svg", None).await;
    let uri = format!("/ext/canvas/v1/canvases/{id}/files/svg1");
    let (status, _, _) = api
        .raw(
            Method::PUT,
            &uri,
            Some("image/svg+xml"),
            b"<svg xmlns='http://www.w3.org/2000/svg'><script>alert(1)</script></svg>".to_vec(),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let response = api
        .router
        .clone()
        .oneshot(Request::get(&uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let headers = response.headers().clone();
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert_eq!(
        headers["content-security-policy"],
        "default-src 'none'; sandbox"
    );
    assert!(!to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn an_element_is_replaced_only_by_a_newer_copy() {
    let folder = tempfile::tempdir().unwrap();
    let (api, host) = client(folder.path());
    let id = api.canvas("Reconcile", None).await;
    let scene = format!("/ext/canvas/v1/canvases/{id}/scene");
    api.post(
        &scene,
        json!({ "elements": [element("r1", "rectangle", 5, 50, "a0")] }),
    )
    .await;
    host.clear();

    // Older, then same version with a higher nonce: both lose.
    let mut older = element("r1", "rectangle", 4, 1, "a0");
    older["width"] = json!(999);
    let mut higher_nonce = element("r1", "rectangle", 5, 60, "a0");
    higher_nonce["width"] = json!(999);
    let (_, outcome) = api
        .post(&scene, json!({ "elements": [older, higher_nonce] }))
        .await;
    assert_eq!(outcome["applied"], 0);
    assert_eq!(outcome["scene_version"], 1);
    // The stored copy comes back to the sender, once.
    assert_eq!(outcome["stale"].as_array().unwrap().len(), 1);
    assert_eq!(outcome["stale"][0]["versionNonce"], 50);
    assert!(host.published().is_empty(), "nothing changed, nothing said");

    // Same version, lower nonce: it wins; a newer version wins.
    let mut lower_nonce = element("r1", "rectangle", 5, 40, "a0");
    lower_nonce["width"] = json!(120);
    let (_, outcome) = api.post(&scene, json!({ "elements": [lower_nonce] })).await;
    assert_eq!(
        outcome,
        json!({ "applied": 1, "scene_version": 2, "stale": [] })
    );
    let (_, read) = api.get(&scene).await;
    assert_eq!(read["elements"][0]["width"], 120);
    assert_eq!(host.published_names(), ["scene_saved", "operation_applied"]);

    // A deleted Element leaves the scene, and an older copy never brings it back.
    let mut deleted = element("r1", "rectangle", 6, 3, "a0");
    deleted["isDeleted"] = json!(true);
    api.post(&scene, json!({ "elements": [deleted] })).await;
    api.post(
        &scene,
        json!({ "elements": [element("r1", "rectangle", 5, 1, "a0")] }),
    )
    .await;
    let (_, read) = api.get(&scene).await;
    assert!(ids(&read).is_empty());
    let (_, with_deleted) = api.get(&format!("{scene}?deleted=true")).await;
    assert_eq!(ids(&with_deleted), ["r1"]);
    assert_eq!(with_deleted["elements"][0]["isDeleted"], true);
}

#[tokio::test]
async fn a_bad_element_or_file_is_refused_whole() {
    let folder = tempfile::tempdir().unwrap();
    let (api, _) = client(folder.path());
    let id = api.canvas("Strict", None).await;
    let (status, error) = api
        .post(
            &format!("/ext/canvas/v1/canvases/{id}/scene"),
            json!({ "elements": [element("ok", "rectangle", 1, 1, "a0"), { "id": "x" }] }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    let (_, scene) = api
        .get(&format!("/ext/canvas/v1/canvases/{id}/scene"))
        .await;
    assert!(ids(&scene).is_empty(), "nothing of a refused save");

    let (status, _, _) = api
        .raw(
            Method::PUT,
            &format!("/ext/canvas/v1/canvases/{id}/files/f1"),
            Some("text/html"),
            b"<script>".to_vec(),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, _) = api
        .raw(
            Method::GET,
            &format!("/ext/canvas/v1/canvases/{id}/files/f1"),
            None,
            Vec::new(),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // A file is stored once: the second upload changes nothing.
    for expected in [StatusCode::CREATED, StatusCode::OK] {
        let (status, _, _) = api
            .raw(
                Method::PUT,
                &format!("/ext/canvas/v1/canvases/{id}/files/f2"),
                Some("image/jpeg"),
                vec![1, 2, 3],
            )
            .await;
        assert_eq!(status, expected);
    }
}

#[tokio::test]
async fn a_trashed_canvas_takes_no_drawing() {
    let folder = tempfile::tempdir().unwrap();
    let (api, _) = client(folder.path());
    let id = api.canvas("Closed", None).await;
    api.post(&format!("/ext/canvas/v1/canvases/{id}/trash"), json!({}))
        .await;
    let (status, _) = api
        .post(
            &format!("/ext/canvas/v1/canvases/{id}/scene"),
            json!({ "elements": [element("r1", "rectangle", 1, 1, "a0")] }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
}
