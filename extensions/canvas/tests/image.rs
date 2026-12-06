//! The image of a Canvas at the HTTP seam (ADR-0011): the SVG a browser sends
//! when it saves a version of the scene, rasterized in PNG by the daemon with
//! Excalidraw's fonts (`view`), whole or a zone enlarged; and the exports
//! (PNG, SVG, `.excalidraw`).

mod common;

use common::{client, draw, excalidraw_svg, user, Role, SVG_ORIGIN};
use pdo_extension_kit::axum::http::{HeaderMap, Method, StatusCode};
use pdo_extension_kit::serde_json::{self, json, Value};
use resvg::tiny_skia::Pixmap;

/// The pixels of `png` darker than mid grey: ink.
fn ink(png: &[u8]) -> usize {
    let pixmap = Pixmap::decode_png(png).expect("a PNG");
    pixmap
        .pixels()
        .iter()
        .filter(|p| u16::from(p.red()) + u16::from(p.green()) + u16::from(p.blue()) < 3 * 128)
        .count()
}

fn size(png: &[u8]) -> (u32, u32) {
    let pixmap = Pixmap::decode_png(png).expect("a PNG");
    (pixmap.width(), pixmap.height())
}

fn header(headers: &HeaderMap, name: &str) -> String {
    headers[name].to_str().unwrap().to_string()
}

#[tokio::test]
async fn view_rasterizes_the_last_image_with_its_bounds_in_canvas_coordinates() {
    let folder = tempfile::tempdir().unwrap();
    let (api, _) = client(folder.path());
    let id = api.canvas("Funnel", None).await;
    let version = draw(&api, &id).await;

    let (status, render) = api
        .get(&format!("/ext/canvas/v1/canvases/{id}/render"))
        .await;
    assert_eq!(status, StatusCode::OK, "{render}");
    assert_eq!(
        render["bounds"],
        json!({ "x": -100.0, "y": 50.0, "width": 420.0, "height": 180.0 })
    );
    assert_eq!(render["scene_version"], version);
    assert_eq!(render["stale"], false);
    assert_eq!(render["rendered_by"], "local-operator");

    let (status, headers, png) = api
        .send(
            Method::GET,
            &format!("/ext/canvas/v1/canvases/{id}/view"),
            None,
            vec![],
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, "content-type"), "image/png");
    assert_eq!(header(&headers, "x-canvas-bounds"), "-100,50,420,180");
    assert_eq!(header(&headers, "x-canvas-area"), "-100,50,420,180");
    assert_eq!(header(&headers, "x-canvas-scale"), "2");
    assert_eq!(header(&headers, "x-canvas-pixels"), "840,360");
    // Enlarged twice: a small sketch stays sharp.
    assert_eq!(size(&png), (840, 360));
    assert!(ink(&png) > 2000, "the rectangle and the text are drawn");
}

#[tokio::test]
async fn texts_are_drawn_in_excalidraws_fonts() {
    let folder = tempfile::tempdir().unwrap();
    let (api, _) = client(folder.path());
    let id = api.canvas("Fonts", None).await;
    let text_zone = "-70,105,180,30";
    let mut inks = Vec::new();
    for family in ["Excalifont, Xiaolai, Segoe UI Emoji", "Liberation Sans"] {
        let svg = excalidraw_svg().replace("Excalifont, Xiaolai, Segoe UI Emoji", family);
        let (_, saved) = api
            .post(
                &format!("/ext/canvas/v1/canvases/{id}/scene"),
                json!({ "elements": [common::element(family, "text", 1, 1, "a0")] }),
            )
            .await;
        let (status, _) = api
            .put(
                &format!("/ext/canvas/v1/canvases/{id}/render"),
                json!({
                    "scene_version": saved["scene_version"], "x": SVG_ORIGIN.0,
                    "y": SVG_ORIGIN.1, "svg": svg,
                }),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        let (status, png, _) = api
            .raw(
                Method::GET,
                &format!("/ext/canvas/v1/canvases/{id}/view?zone={text_zone}"),
                None,
                vec![],
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        inks.push(ink(&png));
    }
    assert!(inks[0] > 1000, "the text is drawn: {inks:?}");
    assert_ne!(inks[0], inks[1], "in Excalifont, not in a fallback font");
}

#[tokio::test]
async fn a_zone_is_cropped_and_enlarged_and_refused_off_the_canvas() {
    let folder = tempfile::tempdir().unwrap();
    let (api, _) = client(folder.path());
    let id = api.canvas("Funnel", None).await;
    draw(&api, &id).await;
    let view = |zone: &str| {
        let api = api.clone();
        let uri = format!("/ext/canvas/v1/canvases/{id}/view?zone={zone}");
        async move { api.send(Method::GET, &uri, None, vec![]).await }
    };

    // Around the text: 220 units wide, enlarged 8 times.
    let (status, headers, png) = view("-70,100,220,40").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, "x-canvas-area"), "-70,100,220,40");
    assert_eq!(header(&headers, "x-canvas-scale"), "8");
    assert_eq!(size(&png), (1760, 320));
    assert!(ink(&png) > 20_000, "the text, enlarged");

    // Inside the rectangle, away from the text: only the background.
    let (status, _, png) = view("-80,180,50,30").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ink(&png), 0);

    let (status, _, body) = view("1000,1000,50,50").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let error: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        error["message"],
        "the zone 1000,1000,50,50 is outside the canvas, whose bounds are -100,50,420,180 (x,y,w,h)"
    );
    let (status, _, _) = view("1,2,3").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn the_image_follows_the_last_saved_version_of_the_scene() {
    let folder = tempfile::tempdir().unwrap();
    let (api, host) = client(folder.path());
    let id = api.canvas("Funnel", None).await;
    let render_uri = format!("/ext/canvas/v1/canvases/{id}/render");

    // No browser drew it yet.
    let (status, error) = api.get(&render_uri).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("has no image yet"));

    let scene_uri = format!("/ext/canvas/v1/canvases/{id}/scene");
    assert_eq!(api.get(&scene_uri).await.1["render_version"], Value::Null);
    let first = draw(&api, &id).await;
    let second = draw(&api, &id).await;
    assert_eq!(second, first + 1);
    // The scene says which version its image shows: a browser behind sends one.
    assert_eq!(api.get(&scene_uri).await.1["render_version"], second);
    // A browser late with the image of an older version: not kept.
    let (status, outcome) = api
        .put(
            &render_uri,
            json!({ "scene_version": first, "x": 0, "y": 0, "svg": excalidraw_svg() }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(outcome, json!({ "kept": false, "scene_version": second }));
    let (_, render) = api.get(&render_uri).await;
    assert_eq!(render["bounds"]["x"], -100.0);

    // A version the scene never had.
    let (status, _) = api
        .put(
            &render_uri,
            json!({ "scene_version": second + 1, "x": 0, "y": 0, "svg": excalidraw_svg() }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // The scene changes, the image is not drawn yet: stale.
    api.post(
        &format!("/ext/canvas/v1/canvases/{id}/scene"),
        json!({ "elements": [common::element("r2", "ellipse", 1, 1, "a1")] }),
    )
    .await;
    let (_, render) = api.get(&render_uri).await;
    assert_eq!(render["stale"], true);
    assert_eq!(render["canvas_scene_version"], second + 1);

    // An image is no change of the scene: nothing published.
    host.clear();
    draw(&api, &id).await;
    assert_eq!(
        host.published_names(),
        ["scene_saved", "operation_applied"],
        "the save only"
    );

    // Not an SVG.
    let (status, _) = api
        .put(
            &render_uri,
            json!({ "scene_version": 1, "x": 0, "y": 0, "svg": "<html>" }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn reading_a_canvas_views_it_and_writing_draws_its_image() {
    let folder = tempfile::tempdir().unwrap();
    let (api, host) = client(folder.path());
    let id = api.canvas("Funnel", Some("prj-1")).await;
    draw(&api, &id).await;
    let reader = api.as_actor(user("rita"));
    host.member(&user("rita"), "prj-1", Role::Reader);
    let (status, _, _) = reader
        .raw(
            Method::GET,
            &format!("/ext/canvas/v1/canvases/{id}/view"),
            None,
            vec![],
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = reader
        .put(
            &format!("/ext/canvas/v1/canvases/{id}/render"),
            json!({ "scene_version": 1, "x": 0, "y": 0, "svg": excalidraw_svg() }),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let stranger = api.as_actor(user("sam"));
    host.member(&user("sam"), "prj-2", Role::Maintainer);
    let (status, _, _) = stranger
        .raw(
            Method::GET,
            &format!("/ext/canvas/v1/canvases/{id}/export?format=excalidraw"),
            None,
            vec![],
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // In the Trash: no new image, the last one still read.
    api.post(&format!("/ext/canvas/v1/canvases/{id}/trash"), json!({}))
        .await;
    let (status, _) = api
        .put(
            &format!("/ext/canvas/v1/canvases/{id}/render"),
            json!({ "scene_version": 1, "x": 0, "y": 0, "svg": excalidraw_svg() }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn a_canvas_exports_as_png_svg_and_excalidraw() {
    let folder = tempfile::tempdir().unwrap();
    let (api, _) = client(folder.path());
    let id = api.canvas("Sign-up: funnel", None).await;
    draw(&api, &id).await;
    let image = json!({
        "id": "i1", "type": "image", "fileId": "f00d", "status": "saved",
        "version": 1, "versionNonce": 1, "index": "a1", "isDeleted": false,
    });
    api.post(
        &format!("/ext/canvas/v1/canvases/{id}/scene"),
        json!({ "elements": [image], "background": "#fff9db" }),
    )
    .await;
    api.raw(
        Method::PUT,
        &format!("/ext/canvas/v1/canvases/{id}/files/f00d"),
        Some("image/png"),
        vec![1, 2, 3],
    )
    .await;
    let export = |format: &str| {
        let api = api.clone();
        let uri = format!("/ext/canvas/v1/canvases/{id}/export?format={format}");
        async move { api.send(Method::GET, &uri, None, vec![]).await }
    };

    let (status, headers, png) = export("png").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, "content-type"), "image/png");
    assert_eq!(
        header(&headers, "content-disposition"),
        "attachment; filename=\"Sign-up_ funnel.png\"; filename*=UTF-8''Sign-up_%20funnel.png"
    );
    assert_eq!(size(&png), (840, 360));

    let (status, headers, svg) = export("svg").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, "content-type"), "image/svg+xml");
    assert_eq!(
        header(&headers, "content-security-policy"),
        "default-src 'none'; sandbox"
    );
    // With the fonts its texts use, to open anywhere.
    let svg = String::from_utf8(svg).unwrap();
    assert!(svg.contains(r#"@font-face{font-family:"Excalifont";src:url(data:font/woff2;base64,"#));
    assert!(svg.ends_with(&excalidraw_svg()[excalidraw_svg().find("<!--").unwrap()..]));

    let (status, _, file) = export("excalidraw").await;
    assert_eq!(status, StatusCode::OK);
    let file: Value = serde_json::from_slice(&file).unwrap();
    assert_eq!(file["type"], "excalidraw");
    let ids: Vec<&str> = file["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["r1", "i1"]);
    assert_eq!(file["appState"]["viewBackgroundColor"], "#fff9db");
    assert_eq!(
        file["files"]["f00d"]["dataURL"],
        "data:image/png;base64,AQID"
    );

    let (status, _, _) = export("pdf").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
