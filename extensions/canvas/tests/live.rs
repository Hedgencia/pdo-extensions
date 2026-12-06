//! The live seam of `canvas` (CAN-3, ADR-0011): real WebSocket clients on the
//! router served on a local port, saves through the HTTP API. The Actor of a
//! request comes from the header `x-actor` (the core, for its part, sets it
//! from the session).

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::{element, user, Client, FakeHost, Role};
use futures_util::{SinkExt, StreamExt};
use pdo_extension_kit::axum::extract::Request;
use pdo_extension_kit::axum::http::{header, Method, StatusCode};
use pdo_extension_kit::axum::middleware::{self, Next};
use pdo_extension_kit::axum::response::Response;
use pdo_extension_kit::axum::Router;
use pdo_extension_kit::serde_json::{self, json, Value};
use pdo_extension_kit::Actor;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

/// The Actor named by `x-actor`: a user of `iam`, or the local operator.
fn actor_of(name: Option<&str>) -> Actor {
    match name {
        Some(name) if name != "local" => user(name),
        _ => Actor::LocalOperator,
    }
}

/// Sets the Actor `x-actor` names, when it names one.
async fn set_actor(mut request: Request, next: Next) -> Response {
    let name = request
        .headers()
        .get("x-actor")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    if let Some(name) = name {
        request.extensions_mut().insert(actor_of(Some(&name)));
    }
    next.run(request).await
}

struct Server {
    address: String,
    host: Arc<FakeHost>,
    extension: Arc<pdo_ext_canvas::Canvas>,
    router: Router,
    _folder: tempfile::TempDir,
}

/// `canvas` served on a local port.
async fn server() -> Server {
    let folder = tempfile::tempdir().unwrap();
    let host = Arc::new(FakeHost::default());
    let (extension, router) = common::start(folder.path(), host.clone());
    let router = router.layer(middleware::from_fn(set_actor));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let served = router.clone();
    tokio::spawn(async move {
        pdo_extension_kit::axum::serve(listener, served)
            .await
            .unwrap();
    });
    Server {
        address,
        host,
        extension,
        router,
        _folder: folder,
    }
}

impl Server {
    /// A client of the HTTP API on behalf of `name`.
    fn api(&self, name: &str) -> Client {
        Client::new(self.router.clone()).as_actor(actor_of(Some(name)))
    }

    /// Saves `elements` as `name`, from the live session `session` if any:
    /// the status and the answer.
    async fn save(
        &self,
        name: &str,
        canvas: &str,
        session: Option<&str>,
        elements: Vec<Value>,
    ) -> (StatusCode, Value) {
        let mut request = pdo_extension_kit::axum::http::Request::builder()
            .method(Method::POST)
            .uri(format!("/ext/canvas/v1/canvases/{canvas}/scene"))
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(session) = session {
            request = request.header("x-canvas-session", session);
        }
        let mut request = request
            .body(pdo_extension_kit::axum::body::Body::from(
                json!({ "elements": elements }).to_string(),
            ))
            .unwrap();
        request.extensions_mut().insert(actor_of(Some(name)));
        let response = tower::ServiceExt::oneshot(self.router.clone(), request)
            .await
            .unwrap();
        let status = response.status();
        let bytes = pdo_extension_kit::axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn open(&self, path: &str, name: &str) -> Result<Socket, u16> {
        let mut request = format!("ws://{}/ext/canvas{path}", self.address)
            .into_client_request()
            .unwrap();
        request
            .headers_mut()
            .insert("x-actor", name.parse().unwrap());
        match tokio_tungstenite::connect_async(request).await {
            Ok((ws, _)) => Ok(Socket { ws }),
            Err(tokio_tungstenite::tungstenite::Error::Http(response)) => {
                Err(response.status().as_u16())
            }
            Err(error) => panic!("{error}"),
        }
    }

    /// `name` opens `canvas` live: the socket and its welcome.
    async fn join(&self, canvas: &str, name: &str) -> (Socket, Value) {
        let mut socket = self
            .open(&format!("/v1/canvases/{canvas}/live"), name)
            .await
            .unwrap_or_else(|status| panic!("refused: {status}"));
        let welcome = socket.next_of("welcome").await;
        (socket, welcome)
    }
}

struct Socket {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

/// How long a message may take: the bar of the ticket, one second.
const WITHIN: Duration = Duration::from_secs(1);

impl Socket {
    async fn send(&mut self, message: Value) {
        self.ws
            .send(Message::Text(message.to_string().into()))
            .await
            .unwrap();
    }

    /// The next JSON message, within [`WITHIN`]; `None` past it.
    async fn next(&mut self) -> Option<Value> {
        loop {
            match tokio::time::timeout(WITHIN, self.ws.next()).await {
                Ok(Some(Ok(Message::Text(text)))) => {
                    return Some(serde_json::from_str(&text).unwrap())
                }
                Ok(Some(Ok(Message::Close(_)))) | Ok(None) | Err(_) => return None,
                Ok(Some(Ok(_))) => continue,
                Ok(Some(Err(error))) => panic!("{error}"),
            }
        }
    }

    /// The next message of type `kind`, the others skipped.
    async fn next_of(&mut self, kind: &str) -> Value {
        loop {
            let message = self
                .next()
                .await
                .unwrap_or_else(|| panic!("no `{kind}` within {WITHIN:?}"));
            if message["type"] == kind {
                return message;
            }
        }
    }

    /// Nothing of type `kind` arrives within a short while.
    async fn none_of(&mut self, kind: &str) {
        while let Ok(Some(Ok(message))) =
            tokio::time::timeout(Duration::from_millis(250), self.ws.next()).await
        {
            if let Message::Text(text) = message {
                let message: Value = serde_json::from_str(&text).unwrap();
                assert_ne!(message["type"], kind, "unexpected {message}");
            }
        }
    }

    async fn close(mut self) {
        let _ = self.ws.close(None).await;
    }
}

fn ids(elements: &Value) -> Vec<String> {
    let mut ids: Vec<String> = elements
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn a_change_reaches_the_others_within_a_second_never_its_sender() {
    let server = server().await;
    let canvas = server.api("ana").canvas("Board", None).await;
    let (mut ana, welcome) = server.join(&canvas, "ana").await;
    assert_eq!(welcome["read_only"], false);
    assert_eq!(welcome["sentence"], Value::Null);
    let session = welcome["session"].as_str().unwrap().to_string();
    let (mut bob, _) = server.join(&canvas, "bob").await;

    let (status, saved) = server
        .save(
            "ana",
            &canvas,
            Some(&session),
            vec![element("r1", "rectangle", 1, 10, "a0")],
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    let relayed = bob.next_of("elements").await;
    assert_eq!(ids(&relayed["elements"]), ["r1"]);
    assert_eq!(relayed["elements"][0]["type"], "rectangle");
    assert_eq!(relayed["scene_version"], saved["scene_version"]);
    ana.none_of("elements").await;

    // A save that changes nothing relays nothing.
    server
        .save(
            "ana",
            &canvas,
            Some(&session),
            vec![element("r1", "rectangle", 1, 10, "a0")],
        )
        .await;
    bob.none_of("elements").await;
}

#[tokio::test]
async fn simultaneous_changes_keep_both_elements_and_the_same_one_converges() {
    let server = server().await;
    let canvas = server.api("ana").canvas("Board", None).await;
    let base = vec![
        element("a", "rectangle", 1, 1, "a0"),
        element("b", "ellipse", 1, 1, "a1"),
    ];
    server.save("ana", &canvas, None, base).await;
    let (mut ana, welcome_a) = server.join(&canvas, "ana").await;
    let (mut bob, welcome_b) = server.join(&canvas, "bob").await;
    let (sa, sb) = (
        welcome_a["session"].as_str().unwrap().to_string(),
        welcome_b["session"].as_str().unwrap().to_string(),
    );

    // Each moves a different Element, at the same time.
    let mut moved_a = element("a", "rectangle", 2, 50, "a0");
    moved_a["x"] = json!(300);
    let mut moved_b = element("b", "ellipse", 2, 60, "a1");
    moved_b["x"] = json!(-300);
    let (save_a, save_b) = tokio::join!(
        server.save("ana", &canvas, Some(&sa), vec![moved_a]),
        server.save("bob", &canvas, Some(&sb), vec![moved_b]),
    );
    assert_eq!((save_a.0, save_b.0), (StatusCode::OK, StatusCode::OK));
    assert_eq!(ids(&bob.next_of("elements").await["elements"]), ["a"]);
    assert_eq!(ids(&ana.next_of("elements").await["elements"]), ["b"]);

    // Both change the colour of the same Element from version 2, each from
    // its copy: the lower nonce wins, whatever the order of arrival; the
    // loser gets the winner's copy. An Element is replaced whole.
    let mut by_a = element("a", "rectangle", 3, 900, "a0");
    by_a["x"] = json!(300);
    by_a["strokeColor"] = json!("#ff0000");
    let mut by_b = by_a.clone();
    by_b["versionNonce"] = json!(100);
    by_b["strokeColor"] = json!("#0000ff");
    let (_, first) = server
        .save("ana", &canvas, Some(&sa), vec![by_a.clone()])
        .await;
    assert_eq!(first["stale"], json!([]));
    assert_eq!(
        bob.next_of("elements").await["elements"][0]["strokeColor"],
        "#ff0000"
    );
    let (_, second) = server
        .save("bob", &canvas, Some(&sb), vec![by_b.clone()])
        .await;
    assert_eq!(second["applied"], 1, "bob's lower nonce wins");
    // Ana receives bob's copy, the one every side keeps.
    let relayed = ana.next_of("elements").await;
    assert_eq!(relayed["elements"][0]["strokeColor"], "#0000ff");

    // The other order: ana's copy, with the higher nonce, loses to the stored
    // one, and her answer brings it back.
    let mut late = by_a.clone();
    late["versionNonce"] = json!(500);
    late["strokeColor"] = json!("#00ff00");
    let (_, answer) = server.save("ana", &canvas, Some(&sa), vec![late]).await;
    assert_eq!(answer["applied"], 0);
    assert_eq!(answer["stale"][0]["strokeColor"], "#0000ff");
    bob.none_of("elements").await;

    let (_, scene) = server
        .api("ana")
        .get(&format!("/ext/canvas/v1/canvases/{canvas}/scene"))
        .await;
    let stored: Vec<&Value> = scene["elements"].as_array().unwrap().iter().collect();
    assert_eq!(stored[0]["x"], 300);
    assert_eq!(stored[0]["strokeColor"], "#0000ff");
    assert_eq!(stored[1]["x"], -300);
}

#[tokio::test]
async fn an_image_pasted_by_one_shows_for_the_other() {
    let server = server().await;
    let canvas = server.api("ana").canvas("Board", None).await;
    let (_ana, welcome) = server.join(&canvas, "ana").await;
    let (mut bob, _) = server.join(&canvas, "bob").await;
    let png = vec![0x89, b'P', b'N', b'G', 1, 2, 3];
    let (status, _, _) = server
        .api("ana")
        .raw(
            Method::PUT,
            &format!("/ext/canvas/v1/canvases/{canvas}/files/img1"),
            Some("image/png"),
            png.clone(),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let mut image = element("i1", "image", 1, 5, "a0");
    image["fileId"] = json!("img1");
    server
        .save("ana", &canvas, welcome["session"].as_str(), vec![image])
        .await;

    let relayed = bob.next_of("elements").await;
    assert_eq!(relayed["elements"][0]["fileId"], "img1");
    let (status, bytes, mime) = server
        .api("bob")
        .raw(
            Method::GET,
            &format!("/ext/canvas/v1/canvases/{canvas}/files/img1"),
            None,
            Vec::new(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, png);
    assert_eq!(mime.as_deref(), Some("image/png"));
}

#[tokio::test]
async fn pointers_names_and_selections_are_relayed_then_cleared_on_leaving() {
    let server = server().await;
    let canvas = server.api("ana").canvas("Board", None).await;
    let (mut ana, _) = server.join(&canvas, "ana").await;
    let (mut camille, welcome) = server.join(&canvas, "camille").await;
    let session = welcome["session"].clone();

    // Each sees the other at once, named by the core.
    let arrived = ana.next_of("presence").await;
    assert_eq!(arrived["session"], session);
    assert_eq!(arrived["name"], "Camille");
    assert_eq!(arrived["actor"], "iam:camille");
    assert_eq!(arrived["pointer"], Value::Null);
    assert_eq!(camille.next_of("presence").await["name"], "Ana");

    camille
        .send(
            json!({ "type": "pointer", "x": 120.5, "y": -40, "tool": "pointer", "button": "down" }),
        )
        .await;
    let moved = ana.next_of("presence").await;
    assert_eq!(
        moved["pointer"],
        json!({ "x": 120.5, "y": -40.0, "tool": "pointer" })
    );
    assert_eq!(moved["button"], "down");
    camille
        .send(json!({ "type": "selection", "ids": ["r1", "t2"] }))
        .await;
    assert_eq!(
        ana.next_of("presence").await["selected"],
        json!(["r1", "t2"])
    );
    // A name cannot be claimed: the daemon stamps it.
    camille
        .send(json!({ "type": "pointer", "x": 1, "y": 1, "name": "Ana" }))
        .await;
    assert_eq!(ana.next_of("presence").await["name"], "Camille");
    camille.none_of("presence").await;

    // A newcomer sees where the others stand.
    let (mut late, _) = server.join(&canvas, "dan").await;
    let mut seen = [
        late.next_of("presence").await,
        late.next_of("presence").await,
    ];
    seen.sort_by_key(|p| p["name"].as_str().unwrap().to_string());
    assert_eq!(seen[1]["name"], "Camille");
    assert_eq!(seen[1]["selected"], json!(["r1", "t2"]));

    camille.close().await;
    assert_eq!(ana.next_of("left").await["session"], session);
    assert_eq!(late.next_of("left").await["session"], session);
}

#[tokio::test]
async fn a_reader_follows_live_and_its_changes_are_refused() {
    let server = server().await;
    let maintainer = user("ana");
    let reader = user("rita");
    server.host.member(&maintainer, "prj-1", Role::Maintainer);
    server.host.member(&reader, "prj-1", Role::Reader);
    let canvas = server.api("ana").canvas("Board", Some("prj-1")).await;
    let (mut rita, welcome) = server.join(&canvas, "rita").await;
    assert_eq!(welcome["read_only"], true);
    assert_eq!(
        welcome["sentence"],
        common::refused_in("prj-1"),
        "why it only looks, as a person reads it"
    );
    let (ana, ana_welcome) = server.join(&canvas, "ana").await;
    assert_eq!(ana_welcome["read_only"], false);
    assert_eq!(rita.next_of("presence").await["read_only"], false);

    server
        .save(
            "ana",
            &canvas,
            ana_welcome["session"].as_str(),
            vec![element("r1", "rectangle", 1, 1, "a0")],
        )
        .await;
    assert_eq!(ids(&rita.next_of("elements").await["elements"]), ["r1"]);

    let (status, refused) = server
        .save(
            "rita",
            &canvas,
            welcome["session"].as_str(),
            vec![element("r1", "rectangle", 9, 1, "a0")],
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(refused["error"], "operation_refused");
    ana.close().await;

    // Who may not read the Canvas does not open it.
    server.host.member(&user("eve"), "prj-2", Role::Maintainer);
    assert_eq!(
        server
            .open(&format!("/v1/canvases/{canvas}/live"), "eve")
            .await
            .err(),
        Some(403)
    );
    assert_eq!(
        server.open("/v1/canvases/nope/live", "ana").await.err(),
        Some(404)
    );
}

#[tokio::test]
async fn a_connection_catches_up_only_when_the_scene_moved() {
    let server = server().await;
    let canvas = server.api("ana").canvas("Board", None).await;
    let (_, saved) = server
        .save(
            "ana",
            &canvas,
            None,
            vec![
                element("r1", "rectangle", 1, 1, "a0"),
                json!({ "id": "gone", "type": "text", "version": 2, "versionNonce": 1,
                        "index": "a1", "isDeleted": true }),
            ],
        )
        .await;
    let version = saved["scene_version"].as_i64().unwrap();
    let (mut bob, _) = server.join(&canvas, "bob").await;

    bob.send(json!({ "type": "sync", "scene_version": version }))
        .await;
    bob.none_of("scene").await;

    bob.send(json!({ "type": "sync", "scene_version": version - 1 }))
        .await;
    let scene = bob.next_of("scene").await;
    assert_eq!(scene["scene_version"], version);
    assert_eq!(ids(&scene["elements"]), ["gone", "r1"], "deleted ones too");

    bob.send(json!({ "type": "sync", "scene_version": null }))
        .await;
    assert_eq!(bob.next_of("scene").await["canvas_id"], canvas);
}

#[tokio::test]
async fn the_list_follows_the_changes_its_reader_may_see() {
    let server = server().await;
    server.host.member(&user("ana"), "prj-1", Role::Maintainer);
    server.host.member(&user("ana"), "prj-2", Role::Maintainer);
    server.host.member(&user("bob"), "prj-1", Role::Developer);
    let mut bob = server.open("/v1/events", "bob").await.unwrap();
    // The subscription is taken once the socket is up.
    tokio::time::sleep(Duration::from_millis(100)).await;

    let api = server.api("ana");
    let hidden = api.canvas("Secret", Some("prj-2")).await;
    let shared = api.canvas("Shared", Some("prj-1")).await;
    let created = bob.next().await.expect("an event");
    assert_eq!(
        created,
        json!({ "type": "canvas_created", "canvas_id": shared })
    );
    api.patch(
        &format!("/ext/canvas/v1/canvases/{shared}"),
        json!({ "name": "Shared plan" }),
    )
    .await;
    assert_eq!(bob.next_of("canvas_changed").await["canvas_id"], shared);
    api.post(
        &format!("/ext/canvas/v1/canvases/{hidden}/trash"),
        json!({}),
    )
    .await;
    api.post(
        &format!("/ext/canvas/v1/canvases/{shared}/trash"),
        json!({}),
    )
    .await;
    assert_eq!(bob.next_of("canvas_trashed").await["canvas_id"], shared);
}

#[tokio::test]
async fn the_trash_closes_the_canvas_for_those_present() {
    let server = server().await;
    let api = server.api("ana");
    let canvas = api.canvas("Board", None).await;
    let (mut bob, _) = server.join(&canvas, "bob").await;
    api.post(
        &format!("/ext/canvas/v1/canvases/{canvas}/trash"),
        json!({}),
    )
    .await;
    assert_eq!(bob.next().await, None, "the connection ends");
    assert_eq!(
        server
            .open(&format!("/v1/canvases/{canvas}/live"), "bob")
            .await
            .err(),
        Some(409)
    );
}

#[tokio::test]
async fn the_nodes_of_a_canvas_change_live_for_all_those_present() {
    use pdo_extension_kit::{Extension, HostedState};
    let server = server().await;
    let api = server.api("ana");
    let canvas = api.canvas("Cockpit", None).await;
    let (mut ana, _) = server.join(&canvas, "ana").await;
    let (mut bob, _) = server.join(&canvas, "bob").await;
    let mut list = server.open("/v1/events", "bob").await.unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;

    let (status, node) = api
        .post(
            &format!("/ext/canvas/v1/canvases/{canvas}/nodes"),
            json!({ "kind": "agent" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = node["id"].as_str().unwrap().to_string();
    // Its poser too: another tab of theirs follows.
    for socket in [&mut ana, &mut bob] {
        let message = socket.next_of("node").await;
        assert_eq!(message["node"]["id"], id);
        assert_eq!(message["node"]["state"], "not_started");
    }
    assert_eq!(
        list.next_of("node_created").await,
        json!({ "type": "node_created", "canvas_id": canvas })
    );

    api.post(&format!("/ext/canvas/v1/nodes/{id}/start"), json!({}))
        .await;
    assert_eq!(bob.next_of("node").await["node"]["state"], "running");

    // The core says its agent waits: those present see it at once.
    let event = server
        .host
        .set_state(&id, HostedState::AwaitingUser, Some("Which region?"));
    server.extension.on_event(&event);
    let waiting = bob.next_of("node").await;
    assert_eq!(waiting["node"]["state"], "awaiting_user");
    assert_eq!(waiting["node"]["session"]["wait_message"], "Which region?");
    assert_eq!(list.next_of("node_changed").await["canvas_id"], canvas);
}
