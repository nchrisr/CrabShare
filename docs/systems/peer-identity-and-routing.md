---
name: peer-identity-and-routing
title: Peer identity and routing
involvement: teach-me
owns:
  - 'src/main.rs'
  - 'src/peer.rs'
  - 'src/origin.rs'
watch:
  - '\.route\(|on_upgrade\(|fallback_service\('
  - 'Uuid::new_v4\(\)'
  - '\.to\b.*\.get(_mut)?\(|\.get(_mut)?\(&?[a-z_]*\.to\b'
---

# Peer identity and routing

**Involvement:** teach-me. A mistake here lets one peer speak as another, or sends a message to a peer it wasn't meant for. Tier 3 item 2.
**The question this card asks of every change:** who decided this peer ID or this recipient, the server or the client?

## Invariants (always true)
- The server assigns every peer ID (`Uuid::new_v4` in the `/ws` handler). A client never chooses its own.
- When relaying, `from` is the sender's real peer ID. `ClientMessage` has no `from` field, so a client value can't get through (D8).
- A message goes to `to` only if `to` is another peer in the sender's own subnet group, which comes from the connection, never the message. An unknown `to`, a peer in another group and the sender itself are dropped alike and logged by type.
- A `/ws` request with an `Origin` header is upgraded only if `Host` is an IP literal, `localhost` or a `.local` name and `Origin` names the same authority (D15). A client without an IPv4 address is refused too, with or without an `Origin` (D5). Refused requests never get a peer ID.
- `welcome` is the first message every peer receives, queued before the peer is visible to anyone else.

## Tripwires (changes that pull you in, even from a trusted area)
- A new route or entry point.
- A new place that creates a peer ID.
- Looking up a recipient by a client-supplied `to`.

## How it breaks
- No incidents yet.

## Checks
- **Programs:** unit tests in `src/peer.rs` (`find_recipient`) and `src/origin.rs`, and `#[tokio::test]`s on `handle_client_message` in `src/main.rs` (real `from`, no cross-group or self delivery, bad input reaches nobody). The origin tests cover the rules, not the wiring: a `curl` upgrade with a foreign `Origin` must get 403.
- **Keep in step:** a change to the host rule in `src/origin.rs` updates `isServableHostname` in `static/app.js` to match.
- **Reviewer:** for each new message path: can a client make it claim another `from`? Can it reach a peer in another subnet group? What happens with an unknown or stale `to`?

## Briefing
How a message travels from one socket to another, which fields the server takes from the client and which it sets itself, and 2 or 3 ways a hostile client could try to break it.
