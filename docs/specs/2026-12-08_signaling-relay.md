# Signaling relay

**Tier:** 3. The server starts reading what browsers send and passing `offer`, `answer` and `ice_candidate` messages from one peer to another. That decides how messages are routed between peers and which sender identity is trusted (tier 3 item 2), adds a client-to-server message type (item 4), and adds sends into other peers' inboxes (item 6). It also handles SDP and ICE payloads, which must never be logged (item 1).
**Systems:** peer-identity-and-routing (teach-me), wire-format (teach-me), state-and-timing (teach-me), privacy-and-logging (teach-me), resource-limits (keep-me-posted), harness-files (teach-me, for the card and `AGENTS.md` updates only).
**Why:** Two browsers can't open a direct WebRTC connection until each has the other's session description (SDP) and network candidates (ICE). They can't reach each other yet, so the server has to carry those few messages between them. Today the server ignores everything a browser sends, so no direct connection can ever start, and nothing after Milestone 2 (M2, signaling) can be built. This affects every user: without the relay, CrabShare can show who is nearby but can't send anything to them.

## Decisions

### 1. A separate `ClientMessage` type for what browsers may send

- **Options:** (a) parse each text frame as `SignalingMessage`, the type the server sends; (b) a separate `ClientMessage` enum with only the messages a client may send.
- **Chosen:** (b), as already agreed in decision 8 of the device names spec (`docs/specs/2026-11-18_device-names.md`). It uses the same `#[serde(tag = "type", rename_all = "snake_case")]` scheme (D8). A client can then never send a server-only message such as `welcome` or `peer_left`: those fail to parse. This change creates the enum with `offer`, `answer` and `ice_candidate`; device names part 2 adds `set_name` to it later.
- **Still uncertain:** nothing.

### 2. Clients don't send `from`; the server fills it in

- **Options:** (a) the client sends `from` and the server overwrites it; (b) `ClientMessage` has no `from` field at all, and the server builds the outgoing message with the sender's real peer ID.
- **Chosen:** (b). With no `from` in the type, there is no client value to forget to overwrite: the rule "never trust client-supplied identity" holds by construction. A client that does send `from` still parses, because serde ignores unknown fields, and its value is thrown away. `deny_unknown_fields` is not used, so newer clients can add fields without breaking older servers.
- **Still uncertain:** nothing.

### 3. Payloads stay opaque strings

- **Options:** (a) keep today's shapes: `sdp: String` for offers and answers, `candidate: String` for ICE; (b) give the ICE candidate structured fields (`candidate`, `sdp_mid`, `sdp_m_line_index`) that the server parses.
- **Chosen:** (a). The server never reads, checks or changes a payload (D1). The browser puts the SDP text in `sdp`, and `JSON.stringify(candidate.toJSON())` in `candidate`; the other browser reverses it. When browsers add fields to a candidate, the server needs no change. Outgoing messages keep today's `SignalingMessage` shapes, so this changes nothing an existing client could notice: no client sends or handles these messages yet, and the current page ignores message types it doesn't know.
- **Still uncertain:** the end-of-candidates signal (a `null` candidate) isn't sent. Browsers don't need it to connect; the M4 work confirms this.

### 4. Who a message can reach

- **Options:** the recipient `to` is looked up (a) anywhere in the peer map; (b) only in the sender's own subnet group.
- **Chosen:** (b). The sender's group comes from the connection task (its `subnet` variable), never from the message. The message is dropped when `to` is not a peer in that group, including when `to` is the sender itself. A peer in another group gets exactly the same treatment as an ID that doesn't exist, so a client can't use the relay to find out whether an ID is connected elsewhere.
- **Still uncertain:** nothing.

### 5. What the sender hears when a message is dropped

- **Options:** (a) nothing; (b) a new server message such as `relay_failed { to }`.
- **Chosen:** (a) for now. A recipient that leaves is already announced with `peer_left`, and the browser's own WebRTC connection attempt times out if the other side never answers. A failure message adds a wire format change that nothing needs yet.
- **Still uncertain:** M4 may show that the page needs to tell "they left" apart from "it timed out" faster. If so, `relay_failed` is an additive message, compatible with older clients.
- **For M4:** any peer in a group can send an offer to any other, and the server can't tell a wanted one from an unwanted one. If the page answers every offer automatically, every peer in the group learns the victim's ICE candidates, which include its local addresses. M4 decides whether answering needs the person's consent.

### 6. A full inbox drops the relay message

- **Options:** (a) `try_send` and drop when the recipient's inbox is full, as for presence messages (D7); (b) wait for room with `send().await`, with a timeout.
- **Chosen:** (a). While a connection task waits, it stops draining its own inbox. Two peers relaying to each other could then each wait on the other's full inbox, the same deadlock D7 already rules out for presence messages. A dropped ICE candidate or offer makes that one connection attempt fail; the browser can retry. This settles the open note on relay messages in D7.
- **How an inbox fills:** the server takes in a sender's messages as fast as the sender sends them, but a recipient's inbox empties only as fast as the recipient's socket takes them. So a fast sender can fill the inbox of a recipient that is reading normally. The 10 second write timeout doesn't help there: it only ends a connection whose single write stalls. Decision 10 limits how fast one sender can push.
- **Still uncertain:** whether a peer connecting to several others at once can burst past 32 queued messages at one recipient. Each connection uses one offer or answer and typically under 20 candidates. The two-tab check at M4 is where this shows up.

### 7. Order of messages between two peers

- **Chosen:** messages from one sender to one recipient arrive in the order they were sent. Each connection task handles its socket's messages one at a time, and each inbox is a single first-in, first-out queue. This matters because a browser must receive the offer before the candidates that belong to it. Nothing new is needed for this; the spec records it so a later change (for example spawning a task per message) doesn't break it unnoticed.
- **Still uncertain:** nothing.

### 8. Bad input is skipped, the connection stays open

- **Chosen:** a text frame that isn't valid JSON, has an unknown or server-only `type`, lacks a field, or has a `to` that isn't a UUID is skipped and logged at debug with a fixed category only: "unparseable client message". Binary frames are skipped and logged at debug as "binary frame". Neither ends the connection: one bad message from a buggy client shouldn't drop the user. Ping, pong and close frames keep their current handling: axum answers pings, and after a close frame the next `recv()` returns `None`, which ends the loop. Nothing is written to the socket in between.
- **Still uncertain:** nothing.

### 9. Logging

- **Chosen:** a relayed message logs at debug, with the sender ID, the message type and the recipient ID: all allowed by D9. A message dropped because `to` isn't in the group logs at debug with the sender ID and type, not the `to` value. A full recipient inbox logs at debug, not warn: a hostile peer can fill a victim's inbox on purpose, and each dropped message would otherwise be one warn line at the default log level. Presence messages keep warn. No log line ever formats a payload. `ClientMessage` doesn't derive `Debug`, so `{:?}` on it doesn't compile and can't leak an SDP; logs use its `type_name()`.
- **Still uncertain:** nothing.

### 10. A per-connection limit on incoming messages

- **Options:** (a) a per-connection limit on incoming messages now; (b) leave it to the public hosting work (Milestone 7, M7).
- **The threat without a limit:** anyone on the same /24, for example on a café's Wi-Fi, can run `websocat`, learn a victim's ID from `welcome`, and loop 16 KB messages at it. The victim's inbox stays full. Its relay messages are dropped, so its connection attempts fail. Its `peer_joined` and `peer_left` share that inbox and are dropped too, so its peer list stays wrong until it reconnects, even after the flood stops (D7). Each dropped presence message is also a warn log line. The Origin check (D15) stops hostile web pages, but not a tool on the network.
- **Chosen:** (a), a token bucket per connection, `MessageBudget`: up to 100 text frames at once, refilled at 20 per second. It is checked before a frame is parsed, so it counts every text frame, junk included, and a flood costs no parsing. A peer connecting to several others at once stays well inside it. A message over the limit is dropped and counted; the count is logged at debug when it reaches a power of two, as the `/ws` refusal count does (D15), so a flood can't flood the log. The connection stays open. At 20 messages a second, one sender can't outpace a recipient that is reading normally, so presence messages aren't crowded out. This is also the general frame limit the device names spec (decision 6) left to this change; `set_name` frames count against it too, and keep their own one-per-second limit.
- **Still uncertain:** the numbers are estimates: tune them from the M4 tests, and revisit them for M7. Found in the `websocat` check: the burst (100) is bigger than an inbox (32), so one sender's burst still overflows a healthy recipient's inbox for a moment (about 37 of 92 dropped there), and a presence message to it could be dropped then. Several hostile peers at once can still fill a victim's inbox; keeping presence messages in their own channel would fix that, and is left for M7 unless M4 shows a need.

## How it could go wrong

**peer-identity-and-routing**
- A future message type is relayed by copying a client struct straight through, bringing a client `from` with it. Caught by decision 2 (no `from` field on `ClientMessage`) and a unit test that a `from` in the JSON is ignored.
- The recipient is looked up across all groups, so a peer could signal someone on another network. Caught by a unit test that `find_recipient` returns nothing for a peer in another subnet, and by the cross-subnet `websocat` check below.
- A client sends `to` equal to its own ID and loops messages back to itself. Caught by a unit test.

**wire-format**
- A server-only message parses as a client message, so a client could inject `welcome` or `peer_left`. Caught by unit tests that those types fail to parse as `ClientMessage`.
- A field rename on `SignalingMessage` breaks the M4 page. Caught by the existing round-trip test on type tags, plus a new test pinning the JSON of a relayed `offer`.

**state-and-timing**
- The send to the recipient happens while the peer map lock is held, or uses `send().await`. Caught by review against the card, and by the design: `find_recipient` returns a cloned `Sender`, and the send happens after the lock block ends with `try_send`.
- Two peers relay to each other at the same time with full inboxes. With `try_send` neither waits, so neither stalls; a unit test checks a full inbox doesn't block.

**privacy-and-logging**
- A log line prints the message with `{:?}`, leaking SDP (which carries local IP addresses). Caught at compile time for `ClientMessage` (no `Debug`), and by review for `SignalingMessage`.
- A debug log of a parse error includes serde's error text, which can quote part of the input. Caught by decision 8: parse errors are logged by fixed category only, never with the error value.

## Changes

**`src/messages.rs`**
- New `ClientMessage`, deserialize only, no `Debug`:
  ```rust
  #[derive(Deserialize)]
  #[serde(tag = "type", rename_all = "snake_case")]
  pub enum ClientMessage {
      Offer { to: Uuid, sdp: String },
      Answer { to: Uuid, sdp: String },
      IceCandidate { to: Uuid, candidate: String },
  }
  ```
- `impl ClientMessage`:
  - `pub fn type_name(&self) -> &'static str`, listing every variant with no `_` arm, like `SignalingMessage::type_name`.
  - `pub fn into_relay(self, from: Uuid) -> Option<(Uuid, SignalingMessage)>`: for a relay message, the recipient's ID and the message to deliver, with `from` set to the given ID. Returns `None` for a message that isn't relayed, so `set_name` (device names part 2) fits without a panicking arm.
- Tests that need to print a `ClientMessage` use `matches!` or `is_err()` instead, so `Debug` never has to be added.

**`src/peer.rs`**
- `pub fn find_recipient(peers: &HashMap<String, HashMap<Uuid, Peer>>, subnet: &str, sender: Uuid, to: Uuid) -> Option<mpsc::Sender<SignalingMessage>>`: a clone of the recipient's `Sender` if `to` is a peer in `subnet` other than `sender`, else `None`. Clones only the `Sender`, not the whole `Peer`.
- `pub fn send_to_one(recipient: Uuid, inbox_sender: &mpsc::Sender<SignalingMessage>, message: SignalingMessage) -> bool`: `try_send`, never waits. Logs a full inbox at debug and a closed one at debug, by type and recipient ID. `send_to_each` keeps its own warn-level logging for presence messages.

**`src/main.rs`**
- The browser branch of the `select!` loop handles `Some(Ok(frame))`: a text frame takes a token from the connection's `MessageBudget` (decision 10), then goes to a new `async fn handle_client_message(peers: &PeerMap, subnet: &str, sender: Uuid, text: &str)`; over the budget, it is dropped and counted. A binary frame is logged and skipped (decision 8); other frames are unchanged.
- `handle_client_message`: parse as `ClientMessage` once (skip on failure, decision 8), then `match` on it. Device names part 2 adds its `set_name` arm here. For a relay message: `into_relay(sender)`; inside a lock block, `find_recipient`; after the block, `send_to_one` or the "not in group" debug log (decision 9).

**`src/limits.rs`** (new)
- `pub struct MessageBudget`: a token bucket, one per connection, owned by the connection task (no lock, no sharing).
- `pub fn new(capacity: u32, refill_per_second: u32, now: Instant) -> MessageBudget`, and `pub fn try_take(&mut self, now: Instant) -> bool`. Taking `now` as an argument keeps it a pure function that tests can drive without sleeping.
- `pub fn record_drop(&mut self) -> Option<u64>`: counts a dropped message; returns the count when it reaches a power of two, for the debug log.
- Constants `MESSAGE_BURST: u32 = 100` and `MESSAGE_PER_SECOND: u32 = 20` in `src/main.rs` beside the other limits.

**`docs/DECISIONS.md`**
- D7: relay messages use `try_send` and drop, logged at debug; the per-connection message limit (decision 10); how a fast sender fills an inbox (decision 6).
- D8: the `ClientMessage` split, its current variants, `from` set by the server, opaque payload strings, and the current list of server messages (the entry's list is out of date).
- D9: `ClientMessage` has no `Debug`; parse failures are logged by fixed category only.

**`docs/systems/`**
- `peer-identity-and-routing.md` and `wire-format.md`: point their checks at the new tests; "How it breaks" no longer says routing isn't built; the wire-format "Programs" line no longer says "none yet".
- `state-and-timing.md`: a full inbox drops presence messages with a warn log and relay messages with a debug log; messages from one sender to one recipient keep their order (decision 7).
- `resource-limits.md`: add the message limit to its invariants.

**Other specs**
- `docs/specs/2026-11-18_device-names.md`: `ClientMessage` already exists (created here), so part 2 adds `set_name` to it; use the log category "unparseable client message"; the general frame limit from its decision 6 is decision 10 here.
- `docs/specs/2026-11-24_live-network-view.md`: showing offer, answer and candidate traffic on the ring moves to M4, when the page first sends them.

**`docs/ROADMAP.md`**
- Tick M2. Its wording covers parsing, routing and join/leave broadcasts; device names part 2 and the heartbeat are separate changes.

**`AGENTS.md`**
- "Where things live": add `src/limits.rs`, the per-connection message limit.

**Housekeeping:** delete `docs/specs/2026-11-25_origin-check.md`; its decisions are already in D15.

## Testing

**Unit tests**
- `src/messages.rs`: `ClientMessage` parses `offer`, `answer` and `ice_candidate`; rejects `welcome`, `peer_joined`, `peer_left`, unknown types, a missing `to`, and a `to` that isn't a UUID; ignores a `from` in the JSON, including one that isn't a UUID (`"from": 123`). `into_relay` sets `from` to the given ID and keeps `to` and the payload. `type_name` matches the tag, checked by parsing a JSON string for each type (`ClientMessage` can't be serialized). The JSON of a relayed `offer` is pinned.
- `src/peer.rs`: `find_recipient` finds a peer in the same subnet; returns `None` for another subnet, an unknown ID, and the sender itself. `send_to_one` delivers, and returns `false` without waiting on a full or closed inbox.
- `src/limits.rs`: the bucket allows a burst of 100, refuses the 101st, allows more after time passes, and never holds more than 100; `record_drop` returns a count at 1, 2, 4, 8 and not between.
- `src/main.rs`, a `#[tokio::test]` on `handle_client_message` with a test `PeerMap` and raw JSON text: B receives `from` equal to A's real ID even when the JSON carries a made-up one; a peer in another group receives nothing; the sender receives nothing when `to` is itself; bad JSON leaves every inbox empty. The budget check in the `select!` loop is covered by the `websocat` flood check below.

**By hand, with `websocat`**
- Two clients on `127.0.0.1`: A sends `{"type":"offer","to":"<B>","sdp":"x","from":"<made up>"}`; B receives it with `from` set to A's real ID. Same for `answer` and `ice_candidate`.
- A third client connected through the machine's LAN address is in another subnet group: an offer from it to A never arrives.
- Send `{"type":"welcome",...}`, plain text and a binary frame: each is skipped, and the connection still relays the next good message.
- Loop a few hundred offers from A to B: B receives about 100 at once and then about 20 a second, and B's peer list still updates when a fourth client joins.
- Run at `RUST_LOG=debug` and read every new log line: no SDP or candidate text.
- Paste a real browser offer and candidate (from DevTools) through the relay, to check their size against the 16 KB limit.

**Can't be checked here:** two real browsers opening a DataChannel through the relay. That is M4.

## Owner steps

1. Review and approve this spec. Approved 2026-12-08.
2. After the build and `/review-loop`: watch the `websocat` demo, then commit on the `signaling-relay` branch and open a pull request to `develop`.
