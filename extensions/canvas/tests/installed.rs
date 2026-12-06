//! What differs when canvas is an installed extension: the kit asks for the
//! routes once, for the handshake, and the daemon starts the extension only
//! after it. The routes handed out before `start` must serve once it ran.

mod common;

use std::sync::Arc;

use common::FakeHost;
use pdo_ext_canvas::Canvas;
use pdo_extension_kit::axum::body::Body;
use pdo_extension_kit::axum::http::{Request, StatusCode};
use pdo_extension_kit::{Extension, ExtensionContext};
use tower::ServiceExt;

async fn status(routes: &pdo_extension_kit::axum::Router, uri: &str) -> StatusCode {
    let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
    routes.clone().oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn routes_taken_before_start_serve_after_it() {
    let folder = tempfile::tempdir().unwrap();
    let canvas = Canvas::new();
    // The handshake: routes first, nothing started.
    let routes = canvas.routes().expect("canvas serves routes");
    assert_eq!(
        status(&routes, "/v1/canvases").await,
        StatusCode::SERVICE_UNAVAILABLE
    );

    // The daemon accepted the handshake and starts the extension.
    canvas.start(&ExtensionContext::new(folder.path()).with_host(Arc::new(FakeHost::default())));
    assert_eq!(status(&routes, "/v1/canvases").await, StatusCode::OK);
    // The screen's files and the icon are routes too.
    assert_eq!(status(&routes, "/icon.svg").await, StatusCode::OK);
    assert_eq!(status(&routes, "/ui/canvas.js").await, StatusCode::OK);
    assert_eq!(status(&routes, "/v1/nope").await, StatusCode::NOT_FOUND);
}

#[test]
fn the_data_folder_the_daemon_gives_is_the_one_of_the_compiled_extension() {
    // Compiled or installed, `start` gets `<data root>/canvas/` and keeps its
    // database, its views and its sent images there: nothing is moved.
    let folder = tempfile::tempdir().unwrap();
    let canvas = Canvas::new();
    canvas.start(&ExtensionContext::new(folder.path()).with_host(Arc::new(FakeHost::default())));
    assert!(folder.path().join("canvas.db").is_file());
}
