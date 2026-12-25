mod device;
mod limits;
mod messages;
mod origin;
mod peer;
mod subnet;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::RawQuery;
use axum::extract::State;
use axum::extract::connect_info::ConnectInfo;
use axum::extract::ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use axum::http::header::USER_AGENT;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, mpsc};
use tower_http::services::ServeDir;
use uuid::Uuid;

use crate::device::connecting_device_kind;
use crate::limits::MessageBudget;
use crate::messages::{ClientMessage, SignalingMessage};
use crate::origin::{REFUSALS, RefusalReason, check_upgrade_origin};
use crate::peer::{Peer, PeerMap, find_recipient, remove_peer, send_to_each, send_to_one};
use crate::subnet::subnet_key;

const HOST: &str = "0.0.0.0";
const PORT: u16 = 3000;
const DEFAULT_MAX_MESSAGE_COUNT: usize = 32;
const SOCKET_WRITE_TIMEOUT: Duration = Duration::from_secs(10);
/// Largest WebSocket message or frame a client may send. Signaling needs a few KB.
const MAX_INCOMING_MESSAGE_BYTES: usize = 16 * 1024;
/// Text and binary messages a client may send at once, and per second after that.
/// A connection to one peer takes about 20; this allows several at once.
const MESSAGE_BURST: u32 = 100;
const MESSAGE_PER_SECOND: u32 = 20;

#[tokio::main]
async fn main() {
    let peers: PeerMap = Arc::new(Mutex::new(HashMap::new()));

    let router = Router::new()
        .route("/ws", get(ws_handler))
        .fallback_service(ServeDir::new("static"))
        .with_state(peers);

    let address = format!("{}:{}", HOST, PORT);
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let listener = TcpListener::bind(&address)
        .await
        .expect("server address should be free to bind; is another instance running?");
    tracing::info!("Server running on {}", &address);
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server should keep running until the process is stopped");
}

async fn ws_handler(
    State(peers): State<PeerMap>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    // Still plain HTTP here, before the 101 response: refuse foreign pages before
    // they get a socket, a group or a peer ID.
    if let Err(reason) = check_upgrade_origin(&headers) {
        return refuse(reason);
    }
    let Some(subnet) = subnet_key(addr) else {
        return refuse(RefusalReason::NotIpv4);
    };

    // Read the rest of the request and set limits.
    // A header is bytes, not text; a value that isn't visible ASCII counts as missing.
    let user_agent = headers
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok());
    let device = connecting_device_kind(query.as_deref(), user_agent);

    let ws = ws
        .max_message_size(MAX_INCOMING_MESSAGE_BYTES)
        .max_frame_size(MAX_INCOMING_MESSAGE_BYTES);

    ws.on_upgrade(move |mut socket: WebSocket| async move {
        // socket is the live WebSocket connection, handle it here.
        let peer_id = Uuid::new_v4();
        tracing::info!("ID: {} assigned to new peer", peer_id);
        tracing::info!(
            "Peer {} connected from subnet {} on {:?}",
            peer_id,
            subnet,
            device
        );

        let (inbox_sender, mut inbox) =
            mpsc::channel::<SignalingMessage>(DEFAULT_MAX_MESSAGE_COUNT);

        let other_peers = {
            let mut map = peers.lock().await;
            if !map.contains_key(&subnet) {
                map.insert(subnet.clone(), HashMap::new());
            }

            let other_peers: Vec<Peer> = map
                .get(&subnet)
                .expect("subnet map should exist because it was just created")
                .values()
                .cloned()
                .collect();

            // Queue the welcome before this peer is visible to anyone else, so it is
            // always the first message the browser receives. try_send doesn't wait,
            // which keeps the no-await-under-the-lock rule.
            let existing_peers: Vec<Uuid> = other_peers.iter().map(|other| other.id).collect();
            let welcome = SignalingMessage::Welcome {
                peer_id: peer_id,
                peers: existing_peers,
            };
            inbox_sender
                .try_send(welcome)
                .expect("new inbox should have room because nothing has been sent to it yet");

            let peer = Peer {
                id: peer_id,
                inbox_sender: inbox_sender,
            };
            map.get_mut(&subnet)
                .expect("subnet map should exist because it was just created")
                .insert(peer_id, peer);

            for key in map.keys() {
                tracing::info!(
                    "{} Active peers on subnet {}",
                    map.get(key).map(|m| m.len()).unwrap_or(0),
                    key
                );
            }

            tracing::info!("Total active subnets: {}", map.len());
            other_peers
        };

        send_to_each(
            other_peers,
            SignalingMessage::PeerJoined { peer_id: peer_id },
        );

        let mut message_budget =
            MessageBudget::new(MESSAGE_BURST, MESSAGE_PER_SECOND, Instant::now());

        loop {
            tokio::select! {
                from_browser = socket.recv() => {
                    match from_browser {
                        None => break,
                        Some(Err(error)) => {
                            if is_message_too_large(error) {
                                tracing::info!(
                                    "Peer {} sent a message too large, closing",
                                    peer_id
                                );
                            }
                            break;
                        }
                        Some(Ok(message @ (Message::Text(_) | Message::Binary(_)))) => {
                            // Both kinds pay first, so neither can flood the server or its log.
                            if !message_budget.try_take(Instant::now()) {
                                if let Some(count) = message_budget.record_drop() {
                                    tracing::debug!(
                                        "Peer {} is over its message budget, {} dropped",
                                        peer_id,
                                        count
                                    );
                                }
                            } else if let Message::Text(text) = message {
                                let text = text.as_str();
                                handle_client_message(&peers, &subnet, peer_id, text).await;
                            } else {
                                tracing::debug!("Peer {} sent a binary frame, skipped", peer_id);
                            }
                        }
                        // axum answers pings itself. After a close frame the next recv()
                        // returns None, which ends the loop.
                        Some(Ok(_)) => {}
                    }
                }
                from_inbox = inbox.recv() => {
                    match from_inbox {
                        None => break,
                        Some(letter) => {
                            let json_msg = serde_json::to_string(&letter)
                                .expect("SignalingMessage should always serialize to JSON");
                            let message = Utf8Bytes::from(json_msg);
                            let write = socket.send(Message::Text(message));

                            // After a timeout the socket may hold half a frame, so never
                            // write to it again: leave the loop and let it drop.
                            match tokio::time::timeout(SOCKET_WRITE_TIMEOUT, write).await {
                                Ok(Ok(())) => {}
                                Ok(Err(_)) => break,
                                Err(_) => {
                                    tracing::info!("Write to peer {} timed out", peer_id);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Close the inbox first, so anyone still holding our Sender fails at once
        // instead of filling a queue nobody reads.
        drop(inbox);

        let remaining_peers = {
            let mut map = peers.lock().await;
            remove_peer(&mut map, &subnet, peer_id)
        };

        let told = send_to_each(
            remaining_peers,
            SignalingMessage::PeerLeft { peer_id: peer_id },
        );
        tracing::info!("Peer {} disconnected, {} peers told", peer_id, told);
    })
}

/// Refuses a `/ws` upgrade: counts it, and logs only the reason's fixed label and the count.
fn refuse(reason: RefusalReason) -> Response {
    if let Some(count) = REFUSALS.record(reason) {
        tracing::info!("/ws upgrade refused: {} ({} so far)", reason.label(), count);
    }
    StatusCode::FORBIDDEN.into_response()
}

/// Acts on one text frame from a client. Bad input is logged by category and skipped.
async fn handle_client_message(peers: &PeerMap, subnet: &str, sender: Uuid, text: &str) {
    // Never log the parse error: serde's message can quote the input.
    let Ok(message) = serde_json::from_str::<ClientMessage>(text) else {
        tracing::debug!(
            "Peer {} sent an unparseable client message, skipped",
            sender
        );
        return;
    };
    let type_name = message.type_name();

    let Some((to, relayed)) = message.into_relay(sender) else {
        return;
    };

    let recipient = {
        let map = peers.lock().await;
        find_recipient(&map, subnet, sender, to)
    };
    let Some(inbox_sender) = recipient else {
        tracing::debug!(
            "Peer {} sent {} to a peer not in its group, dropped",
            sender,
            type_name
        );
        return;
    };

    if send_to_one(to, &inbox_sender, relayed) {
        tracing::debug!("Peer {} sent {} to peer {}", sender, type_name, to);
    }
}

/// Whether a receive error means the client went over `MAX_INCOMING_MESSAGE_BYTES`.
fn is_message_too_large(error: axum::Error) -> bool {
    // axum wraps tungstenite's error, so unwrap it and check for a capacity error.
    let inner = error.into_inner();
    matches!(
        inner.downcast_ref::<tungstenite::Error>(),
        Some(tungstenite::Error::Capacity(_))
    )
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc::Receiver;

    use super::*;

    /// Adds a peer to `subnet` and returns its ID and the receiving end of its inbox.
    async fn add_peer(peers: &PeerMap, subnet: &str) -> (Uuid, Receiver<SignalingMessage>) {
        let (inbox_sender, inbox) = mpsc::channel::<SignalingMessage>(4);
        let id = Uuid::new_v4();
        let peer = Peer {
            id: id,
            inbox_sender: inbox_sender,
        };
        let mut map = peers.lock().await;
        map.entry(subnet.to_string()).or_default().insert(id, peer);
        (id, inbox)
    }

    fn offer_json(to: Uuid, from: &str) -> String {
        format!(r#"{{"type":"offer","from":"{from}","to":"{to}","sdp":"v=0"}}"#)
    }

    #[tokio::test]
    async fn relays_with_the_real_sender_id() {
        let peers: PeerMap = Arc::new(Mutex::new(HashMap::new()));
        let (a, _a_inbox) = add_peer(&peers, "192_168_1").await;
        let (b, mut b_inbox) = add_peer(&peers, "192_168_1").await;
        let forged = Uuid::new_v4();

        handle_client_message(&peers, "192_168_1", a, &offer_json(b, &forged.to_string())).await;

        match b_inbox.try_recv() {
            Ok(SignalingMessage::Offer { from, to, sdp }) => {
                assert_eq!(from, a);
                assert_eq!(to, b);
                assert_eq!(sdp, "v=0");
            }
            other => panic!("expected an offer, got {:?}", other.map(|m| m.type_name())),
        }
    }

    #[tokio::test]
    async fn never_relays_to_another_group() {
        let peers: PeerMap = Arc::new(Mutex::new(HashMap::new()));
        let (a, _a_inbox) = add_peer(&peers, "192_168_1").await;
        let (other, mut other_inbox) = add_peer(&peers, "10_0_0").await;

        handle_client_message(&peers, "192_168_1", a, &offer_json(other, "x")).await;

        assert!(other_inbox.try_recv().is_err());
    }

    #[tokio::test]
    async fn never_relays_to_the_sender_itself() {
        let peers: PeerMap = Arc::new(Mutex::new(HashMap::new()));
        let (a, mut a_inbox) = add_peer(&peers, "192_168_1").await;

        handle_client_message(&peers, "192_168_1", a, &offer_json(a, "x")).await;

        assert!(a_inbox.try_recv().is_err());
    }

    #[tokio::test]
    async fn bad_input_reaches_nobody() {
        let peers: PeerMap = Arc::new(Mutex::new(HashMap::new()));
        let (a, mut a_inbox) = add_peer(&peers, "192_168_1").await;
        let (b, mut b_inbox) = add_peer(&peers, "192_168_1").await;
        let bad = [
            "not json".to_string(),
            format!(r#"{{"type":"welcome","peer_id":"{b}","peers":[]}}"#),
            format!(r#"{{"type":"peer_left","peer_id":"{a}"}}"#),
        ];

        for text in bad {
            handle_client_message(&peers, "192_168_1", a, &text).await;
        }

        assert!(a_inbox.try_recv().is_err());
        assert!(b_inbox.try_recv().is_err());
    }
}
