//! The WebSockets of `canvas` (ADR-0011), JSON text messages both ways.
//!
//! `GET /v1/canvases/{id}/live`: one per Canvas open in a browser, allowed
//! with the Lecture of the Canvas, out of the Trash (refused before the
//! upgrade otherwise; moving it to the Trash closes the connections). The
//! daemon sends:
//!
//! - `{"type": "welcome", "session", "read_only", "sentence"}` once open: its
//!   session (to put in `x-canvas-session` on its saves) and whether it only
//!   looks, and why, as a person reads it (`null` when it draws);
//! - `{"type": "scene", …}` in answer to `sync`, when the scene moved past the
//!   version the browser knows: the whole scene, deleted Elements included;
//! - `{"type": "elements", "scene_version", "elements", "background"}` after
//!   each save of another: the Elements it kept, to reconcile;
//! - `{"type": "presence", "session", "actor", "name", "avatar_url",
//!   "read_only", "pointer", "button", "selected"}` for each other present,
//!   and `{"type": "left", "session"}` when one leaves.
//!
//! The browser sends `{"type": "sync", "scene_version"}` (`null` when it does
//! not know it), `{"type": "pointer", "x", "y", "tool", "button"}` and
//! `{"type": "selection", "ids"}`. Its drawing goes through
//! `POST /v1/canvases/{id}/scene`, never through the socket.
//!
//! `GET /v1/events`: the changes of the Canvases the caller may read,
//! `{"type": <event name>, "canvas_id"}`; `{"type": "resync"}` when it was too
//! slow and missed some (it reads the lists again).

use std::sync::Arc;
use std::time::Duration;

use pdo_extension_kit::axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use pdo_extension_kit::axum::extract::{Path, State};
use pdo_extension_kit::axum::response::{IntoResponse, Response};
use pdo_extension_kit::serde_json::{self, json, Value};
use pdo_extension_kit::Actor;
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::mpsc::unbounded_channel;

use crate::application::live::{Pointer, PresenceChange};
use crate::application::{App, CanvasError};

use super::http::{actor, ApiError, Caller};

/// What a browser sends on its live connection.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Incoming {
    Sync {
        #[serde(default)]
        scene_version: Option<i64>,
    },
    Pointer {
        x: f64,
        y: f64,
        #[serde(default = "pointer_tool")]
        tool: String,
        #[serde(default = "button_up")]
        button: String,
    },
    Selection {
        #[serde(default)]
        ids: Vec<String>,
    },
}

fn pointer_tool() -> String {
    "pointer".into()
}

fn button_up() -> String {
    "up".into()
}

/// Leaves the room when the connection ends, however it ends.
struct Membership {
    app: Arc<App>,
    canvas_id: String,
    session: String,
}

impl Drop for Membership {
    fn drop(&mut self) {
        self.app.live().leave(&self.canvas_id, &self.session);
    }
}

pub async fn connect(
    State(app): State<Arc<App>>,
    caller: Caller,
    Path(id): Path<String>,
    ws: WebSocketUpgrade,
) -> Response {
    let actor = actor(caller);
    // Refused before the upgrade: the browser gets the core's 403, a 404, or
    // a 409 for a Canvas in the Trash (it takes no drawing).
    match app.get(&actor, &id) {
        Err(error) => return ApiError::from(error).into_response(),
        Ok(view) if view.canvas.trashed_at.is_some() => {
            return ApiError::from(CanvasError::Conflict(format!(
                "canvas `{}` is in the trash: restore it first",
                view.canvas.name
            )))
            .into_response()
        }
        Ok(_) => {}
    }
    ws.on_upgrade(move |socket| run(socket, app, actor, id))
}

async fn run(mut socket: WebSocket, app: Arc<App>, actor: Actor, canvas_id: String) {
    let (out, mut outgoing) = unbounded_channel::<String>();
    let joined = match app.join(&actor, &canvas_id, out) {
        Ok(joined) => joined,
        Err(_) => {
            close(&mut socket).await;
            return;
        }
    };
    let membership = Membership {
        app: app.clone(),
        canvas_id: canvas_id.clone(),
        session: joined.session.clone(),
    };
    let welcome = json!({
        "type": "welcome",
        "session": joined.session,
        "read_only": joined.read_only.is_some(),
        "sentence": joined.read_only,
    });
    if send(&mut socket, welcome.to_string()).await.is_err() {
        return;
    }
    loop {
        tokio::select! {
            received = socket.recv() => match received {
                Some(Ok(Message::Text(text))) => {
                    let Ok(incoming) = serde_json::from_str::<Incoming>(&text) else {
                        continue;
                    };
                    if let Some(answer) = answer(&app, &actor, &membership, incoming) {
                        if send(&mut socket, answer.to_string()).await.is_err() {
                            break;
                        }
                    }
                }
                Some(Ok(Message::Close(_))) => {
                    answer_close(&mut socket).await;
                    break;
                }
                Some(Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
            message = outgoing.recv() => match message {
                Some(message) => {
                    if send(&mut socket, message).await.is_err() {
                        break;
                    }
                }
                None => {
                    close(&mut socket).await;
                    break;
                }
            },
        }
    }
}

/// What the daemon does with a message of the browser, and its answer.
fn answer(app: &App, actor: &Actor, member: &Membership, incoming: Incoming) -> Option<Value> {
    let live = app.live();
    match incoming {
        Incoming::Sync { scene_version } => {
            match app.catch_up(actor, &member.canvas_id, scene_version) {
                Ok(Some(scene)) => {
                    let mut message = serde_json::to_value(scene).ok()?;
                    message["type"] = json!("scene");
                    Some(message)
                }
                Ok(None) => None,
                Err(error) => Some(json!({ "type": "error", "message": error.to_string() })),
            }
        }
        Incoming::Pointer { x, y, tool, button } => {
            if x.is_finite() && y.is_finite() {
                let tool = if tool == "laser" {
                    tool
                } else {
                    pointer_tool()
                };
                let button = if button == "down" {
                    button
                } else {
                    button_up()
                };
                live.change(
                    &member.canvas_id,
                    &member.session,
                    PresenceChange::Pointer {
                        pointer: Pointer { x, y, tool },
                        button,
                    },
                );
            }
            None
        }
        Incoming::Selection { ids } => {
            live.change(
                &member.canvas_id,
                &member.session,
                PresenceChange::Selection(ids),
            );
            None
        }
    }
}

pub async fn events(State(app): State<Arc<App>>, caller: Caller, ws: WebSocketUpgrade) -> Response {
    let actor = actor(caller);
    ws.on_upgrade(move |mut socket| async move {
        let mut announcements = app.subscribe();
        loop {
            tokio::select! {
                announcement = announcements.recv() => {
                    let message = match announcement {
                        Ok(a) => {
                            if !app.may(&actor, &a.guard) {
                                continue;
                            }
                            json!({ "type": a.name, "canvas_id": a.canvas_id })
                        }
                        Err(RecvError::Lagged(_)) => json!({ "type": "resync" }),
                        Err(RecvError::Closed) => {
                            close(&mut socket).await;
                            break;
                        }
                    };
                    if send(&mut socket, message.to_string()).await.is_err() {
                        break;
                    }
                }
                received = socket.recv() => match received {
                    Some(Ok(Message::Close(_))) => {
                        answer_close(&mut socket).await;
                        break;
                    }
                    Some(Err(_)) | None => break,
                    Some(Ok(_)) => {}
                },
            }
        }
    })
}

async fn send(socket: &mut WebSocket, text: String) -> Result<(), ()> {
    socket
        .send(Message::Text(text.into()))
        .await
        .map_err(|_| ())
}

/// How long a Close waits for a client that no longer reads (frozen, network
/// down) before the socket is dropped without it.
const CLOSE_WAIT: Duration = Duration::from_secs(1);

/// Answers the client's Close frame before the socket is dropped: without it,
/// the browser sees a 1006, which it counts as a failure. The protocol queued
/// the answer when it read the Close: it remains to flush it.
async fn answer_close(socket: &mut WebSocket) {
    let _ = tokio::time::timeout(CLOSE_WAIT, futures_util::SinkExt::flush(socket)).await;
}

/// Closes the socket from the daemon's side, with a Close frame.
async fn close(socket: &mut WebSocket) {
    let _ = tokio::time::timeout(CLOSE_WAIT, socket.send(Message::Close(None))).await;
}
