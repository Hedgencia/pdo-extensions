//! Who is on a Canvas right now (ADR-0011): a room per open Canvas, a member
//! per live connection. The daemon relays to the others of a room the
//! Elements a save kept, and each member's presence (pointer, selection),
//! stamped with the name the core gives its Actor: a member cannot pass for
//! another. Presence is never stored; it goes with the connection.
//!
//! What a member receives is a JSON text message, sent on its channel; a
//! closed channel (the connection is gone) is skipped until it leaves.

use std::collections::HashMap;
use std::sync::Mutex;

use pdo_extension_kit::serde_json::{json, Value};
use serde::Serialize;
use tokio::sync::mpsc::UnboundedSender;

/// The most Elements a selection relays: past it, the rest is dropped.
pub const SELECTION_MAX: usize = 5_000;

/// Where a member's pointer is, in scene coordinates.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pointer {
    pub x: f64,
    pub y: f64,
    /// `pointer` or `laser`, as Excalidraw names its tools.
    pub tool: String,
}

/// Who a member is, as the core identified it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Identity {
    /// The Actor, as stored (`iam:alice`): one colour per person.
    pub actor: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub read_only: bool,
}

/// A member as the others see it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Presence {
    pub session: String,
    #[serde(flatten)]
    pub identity: Identity,
    pub pointer: Option<Pointer>,
    /// `down` while its button is pressed, `up` otherwise.
    pub button: String,
    pub selected: Vec<String>,
}

/// What a member says of itself.
#[derive(Debug, Clone, PartialEq)]
pub enum PresenceChange {
    Pointer { pointer: Pointer, button: String },
    Selection(Vec<String>),
}

struct Member {
    presence: Presence,
    out: UnboundedSender<String>,
}

impl Member {
    fn send(&self, message: &str) {
        let _ = self.out.send(message.to_string());
    }
}

fn presence_message(presence: &Presence) -> String {
    let mut message = json!({ "type": "presence" });
    if let (Value::Object(message), Ok(Value::Object(presence))) = (
        &mut message,
        pdo_extension_kit::serde_json::to_value(presence),
    ) {
        message.extend(presence);
    }
    message.to_string()
}

/// The rooms of the open Canvases.
#[derive(Default)]
pub struct Live {
    rooms: Mutex<HashMap<String, Vec<Member>>>,
}

impl Live {
    /// `identity` joins the room of `canvas_id`, its messages sent on `out`:
    /// it receives the presence of each member already there, and they its
    /// own. Answers its session: random, unique in the daemon.
    pub fn join(
        &self,
        canvas_id: &str,
        identity: Identity,
        out: UnboundedSender<String>,
    ) -> String {
        let session = uuid::Uuid::new_v4().to_string();
        let member = Member {
            presence: Presence {
                session: session.clone(),
                identity,
                pointer: None,
                button: "up".into(),
                selected: Vec::new(),
            },
            out,
        };
        let mut rooms = self.rooms.lock().unwrap();
        let room = rooms.entry(canvas_id.to_string()).or_default();
        let announced = presence_message(&member.presence);
        for other in room.iter() {
            member.send(&presence_message(&other.presence));
            other.send(&announced);
        }
        room.push(member);
        session
    }

    /// `session` leaves the room of `canvas_id`: the others forget it.
    pub fn leave(&self, canvas_id: &str, session: &str) {
        let mut rooms = self.rooms.lock().unwrap();
        let Some(room) = rooms.get_mut(canvas_id) else {
            return;
        };
        room.retain(|m| m.presence.session != session);
        let message = json!({ "type": "left", "session": session }).to_string();
        for other in room.iter() {
            other.send(&message);
        }
        if room.is_empty() {
            rooms.remove(canvas_id);
        }
    }

    /// `session` moved its pointer or changed its selection: the others see it.
    pub fn change(&self, canvas_id: &str, session: &str, change: PresenceChange) {
        let mut rooms = self.rooms.lock().unwrap();
        let Some(room) = rooms.get_mut(canvas_id) else {
            return;
        };
        let Some(member) = room.iter_mut().find(|m| m.presence.session == session) else {
            return;
        };
        match change {
            PresenceChange::Pointer { pointer, button } => {
                member.presence.pointer = Some(pointer);
                member.presence.button = button;
            }
            PresenceChange::Selection(mut ids) => {
                ids.truncate(SELECTION_MAX);
                member.presence.selected = ids;
            }
        }
        let message = presence_message(&member.presence);
        for other in room.iter().filter(|m| m.presence.session != session) {
            other.send(&message);
        }
    }

    /// Sends `message` to every member of the room of `canvas_id` but the
    /// session it came from, `except`: a session and its Actor, skipped only
    /// when the Actor is the member's (no one silences another's session).
    pub fn relay(&self, canvas_id: &str, except: Option<(&str, &str)>, message: &Value) {
        let rooms = self.rooms.lock().unwrap();
        let Some(room) = rooms.get(canvas_id) else {
            return;
        };
        let message = message.to_string();
        for member in room.iter().filter(|m| {
            except
                != Some((
                    m.presence.session.as_str(),
                    m.presence.identity.actor.as_str(),
                ))
        }) {
            member.send(&message);
        }
    }

    /// Closes the room of `canvas_id` (the Canvas left for the Trash, or for
    /// good): its members' connections end.
    pub fn close(&self, canvas_id: &str) {
        self.rooms.lock().unwrap().remove(canvas_id);
    }

    /// The members on `canvas_id`, in order of arrival.
    pub fn present(&self, canvas_id: &str) -> Vec<Presence> {
        self.rooms
            .lock()
            .unwrap()
            .get(canvas_id)
            .map(|room| room.iter().map(|m| m.presence.clone()).collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdo_extension_kit::serde_json::{self, Value};
    use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

    fn someone(name: &str) -> Identity {
        Identity {
            actor: format!("iam:{name}"),
            name: name.into(),
            avatar_url: None,
            read_only: false,
        }
    }

    fn received(rx: &mut UnboundedReceiver<String>) -> Vec<Value> {
        let mut all = Vec::new();
        while let Ok(m) = rx.try_recv() {
            all.push(serde_json::from_str(&m).unwrap());
        }
        all
    }

    #[test]
    fn a_newcomer_and_those_present_see_each_other() {
        let live = Live::default();
        let (a_out, mut a) = unbounded_channel();
        let (b_out, mut b) = unbounded_channel();
        let first = live.join("c1", someone("ana"), a_out);
        let second = live.join("c1", someone("bob"), b_out);
        assert_ne!(first, second);
        let to_a = received(&mut a);
        assert_eq!(to_a.len(), 1);
        assert_eq!(to_a[0]["type"], "presence");
        assert_eq!(to_a[0]["name"], "bob");
        assert_eq!(to_a[0]["session"], second);
        let to_b = received(&mut b);
        assert_eq!(to_b[0]["name"], "ana");
        assert_eq!(live.present("c1").len(), 2);
        assert!(live.present("c2").is_empty());
    }

    #[test]
    fn presence_goes_to_the_others_and_leaving_clears_it() {
        let live = Live::default();
        let (a_out, mut a) = unbounded_channel();
        let (b_out, mut b) = unbounded_channel();
        let ana = live.join("c1", someone("ana"), a_out);
        live.join("c1", someone("bob"), b_out);
        received(&mut a);
        received(&mut b);
        live.change(
            "c1",
            &ana,
            PresenceChange::Pointer {
                pointer: Pointer {
                    x: 1.5,
                    y: 2.0,
                    tool: "pointer".into(),
                },
                button: "down".into(),
            },
        );
        live.change("c1", &ana, PresenceChange::Selection(vec!["e1".into()]));
        assert!(received(&mut a).is_empty(), "never echoed to its sender");
        let to_b = received(&mut b);
        assert_eq!(to_b.len(), 2);
        assert_eq!(to_b[0]["pointer"]["x"], 1.5);
        assert_eq!(to_b[0]["button"], "down");
        assert_eq!(to_b[1]["selected"][0], "e1");
        assert_eq!(
            to_b[1]["pointer"]["y"], 2.0,
            "the whole presence, each time"
        );
        live.leave("c1", &ana);
        let to_b = received(&mut b);
        assert_eq!(
            to_b[0],
            serde_json::json!({ "type": "left", "session": ana })
        );
        assert_eq!(live.present("c1").len(), 1);
    }

    #[test]
    fn a_relay_skips_its_origin_and_other_canvases() {
        let live = Live::default();
        let (a_out, mut a) = unbounded_channel();
        let (b_out, mut b) = unbounded_channel();
        let (c_out, mut c) = unbounded_channel();
        let ana = live.join("c1", someone("ana"), a_out);
        live.join("c1", someone("bob"), b_out);
        live.join("c2", someone("cyd"), c_out);
        received(&mut a);
        received(&mut b);
        live.relay(
            "c1",
            Some((&ana, "iam:ana")),
            &serde_json::json!({ "type": "elements" }),
        );
        assert!(received(&mut a).is_empty());
        assert_eq!(received(&mut b).len(), 1);
        assert!(received(&mut c).is_empty());
        // Another's session is no excuse: it is relayed to all.
        live.relay(
            "c1",
            Some((&ana, "iam:bob")),
            &serde_json::json!({ "type": "elements" }),
        );
        assert_eq!(received(&mut a).len(), 1);
        assert_eq!(received(&mut b).len(), 1);
        live.close("c1");
        assert!(live.present("c1").is_empty());
        assert!(a.try_recv().is_err(), "the connection's channel ends");
    }

    #[test]
    fn a_selection_is_bounded() {
        let live = Live::default();
        let (a_out, _a) = unbounded_channel();
        let ana = live.join("c1", someone("ana"), a_out);
        let ids = (0..SELECTION_MAX + 10).map(|i| i.to_string()).collect();
        live.change("c1", &ana, PresenceChange::Selection(ids));
        assert_eq!(live.present("c1")[0].selected.len(), SELECTION_MAX);
    }
}
