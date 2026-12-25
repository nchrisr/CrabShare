# Relay follow-ups

**Tier:** 3. It changes what the server logs (tier 3 item 1) and where a client's address is checked for a group (item 3). The other two parts, a documentation fix and two tests, would be tier 1 alone.
**Systems:** resource-limits (teach-me through its tripwire: what the limit counts changes), privacy-and-logging (teach-me), peer-grouping (teach-me), peer-identity-and-routing and state-and-timing (teach-me, both own `src/main.rs`), wire-format (teach-me, tests only), harness-files (teach-me, for `AGENTS.md` and four cards).
**Why:** The review of the signaling relay (`docs/specs/2026-12-08_signaling-relay.md`) left four small points open. The message limit covers text frames only, so binary messages aren't counted. Two lines in `AGENTS.md` describe the relay as it was before it was built, which misleads anyone who follows them. The JSON of `answer` and `ice_candidate` isn't pinned by a test, so a renamed field would only show up when two browsers fail to connect in Milestone 4 (M4, the DataChannel). And one log line formats a client's address, which D9 doesn't allow.

## Decisions

### 1. Binary frames take from the same message budget as text

- **Options:** (a) one budget for text and binary frames; (b) a separate budget for binary; (c) close the connection on a binary frame.
- **Chosen:** (a). No client sends binary frames, so they need no allowance of their own. Every text or binary frame takes one token first. Within the budget, text is handled and binary is logged and skipped, as now. Over it, either kind is dropped and counted by `record_drop`. (c) would go against the relay spec's decision 8, that one bad message from a buggy client doesn't drop the user. Sizes and rates stay the same: 100 at once, 20 per second. Pings, pongs and the separate frames of one split message aren't counted: the WebSocket library handles them, and a whole message is still capped at 16 KB. The docs say so, so nobody reads the budget as a limit on all traffic.
- **Still uncertain:** nothing.

### 2. A non-IPv4 client is refused before the upgrade, with a fixed label

- **Options:** (a) keep the check after the upgrade and take the address out of the log line; (b) check before the upgrade, answer `403 Forbidden`, and count it with the refusals from D15.
- **Chosen:** (b). A client that can't join a group gets no socket, the same as every other refusal, and the log line gets the powers-of-two count without a second counter. `subnet_key` itself doesn't change, so grouping doesn't either. The origin check still runs first. The log level goes from warn to info, like the other refusals.
- **Effect today:** none that a client can see. The server listens on IPv4 only (D5), so this path isn't reached until IPv6 support is added in Milestone 7 (M7, public hosting).
- **Still uncertain:** the page doesn't explain this refusal, so a page opened at an IPv6 address would retry forever. That can't happen until M7, which must handle it along with IPv4 addresses that arrive in IPv6 form (`::ffff:a.b.c.d`), which `subnet_key` treats as IPv6. D5 records both.

### 3. `AGENTS.md` describes the relay as built

- **Chosen:** two lines change.
  - Where things live: `src/peer.rs        Peer, the shared PeerMap, and the helpers that find, message and remove peers`. Naming the job instead of each function keeps it from going out of date again.
  - Never trust client-supplied identity: "`ClientMessage` has no `from` field; the server sets it from the connection when it builds the relayed message. Never add one. Route to `to` only within the sender's subnet."
- **Still uncertain:** nothing.

### 4. Pin the JSON of every relayed message

- **Chosen:** one test each for `answer` and `ice_candidate`, in the shape of the existing `relayed_offer_json_is_pinned`. The wire format doesn't change.
- **Still uncertain:** nothing.

## How it could go wrong

**resource-limits**
- Text frames stop being counted, or a frame takes two tokens, while the branch is rearranged. Caught by the mixed flood check: about 100 pass in total, whatever the mix.
- A burst of binary frames uses up the budget and a real offer after it is dropped. This is intended, and only affects the client that sent them.

**privacy-and-logging**
- The new refusal formats the address after all. Caught by review: the log call takes only `reason.label()` and a count.

**peer-grouping**
- An IPv4 client is refused, or the group is worked out from something else, because the check moved. Caught by the unchanged `subnet_key` tests and by two tabs still seeing each other.

**peer-identity-and-routing**
- Nothing in routing changes. The existing `handle_client_message` tests must pass unedited.

**state-and-timing**
- Rearranging the `select!` loop adds a wait or takes the lock for a frame that is dropped. Caught by review: the budget check stays synchronous and comes before `handle_client_message`, the only lock in that branch.
- rustfmt silently skips a `select!` block it can't fit, so bad layout goes unnoticed. Caught by reading the block's formatting by eye.

**wire-format**
- A pinned test copies a mistake from the code instead of the agreed format. Caught by checking the expected JSON against D8.

**harness-files**
- The new wording drops part of the identity rule. Caught by reading the two lines as a diff: server-set `from`, and same-subnet routing, must both still be there.

## Changes

**`src/main.rs`**
- `ws_handler`: after `check_upgrade_origin`, call `subnet_key(addr)`; on `None`, record `RefusalReason::NotIpv4` and return 403. The check inside `on_upgrade` goes away, and the closure uses the key already worked out. It is counted and answered like the origin refusals. Both share one small helper, `fn refuse(reason: RefusalReason) -> Response`, which records, logs and answers.
- The `select!` loop: text and binary frames both take from `message_budget` before anything else (decision 1).
- The comment on `MESSAGE_BURST` says "text and binary frames".

**`src/origin.rs`**
- `RefusalReason` gains `NotIpv4`, label "not an IPv4 address". `RefusalCounts` holds four counters instead of three.
- The module comment says the file also holds the reasons and counts for every `/ws` refusal.

**`src/limits.rs`**
- The doc comment on `MessageBudget` says text and binary frames. No code change.

**`src/messages.rs`**
- Two tests (decision 4).

**`docs/DECISIONS.md`**
- D5: IPv6 clients get a 403 before the upgrade, logged by label and count; the two M7 notes from decision 2.
- D7: the budget covers text and binary messages; pings, pongs and fragments are not counted.
- D15: refusals also cover non-IPv4 clients, with the same logging.

**`docs/systems/`**
- `resource-limits.md`: the budget covers text and binary messages, not pings, pongs or fragments.
- `wire-format.md`: all three relayed messages are pinned.
- `peer-identity-and-routing.md`: a non-IPv4 client is refused too, with or without an `Origin`.
- `peer-grouping.md`: IPv6 is refused before the upgrade.

**`docs/ROADMAP.md`**
- M4 gains the open question from the relay spec's decision 5: whether answering an offer needs the person's consent, because answering tells the other peer this device's local addresses.

**`docs/specs/`**
- Delete `2026-12-08_signaling-relay.md`: it has shipped, and its lasting decisions are in D7, D8 and D9. Its M4 question moves to the roadmap first. Links to it from the two specs in progress point to those decisions instead.

**`AGENTS.md`**
- The two lines in decision 3.

## Testing

**Unit tests**
- `src/messages.rs`: the two pinned-JSON tests.
- `src/origin.rs`: each `RefusalReason` has its own label and its own counter.
- Everything else passes unedited.

**By hand, at `RUST_LOG=debug`**
- From the browser console on CrabShare's own page, on one `WebSocket`: send 300 binary messages at once. About 100 "binary frame" lines appear, then over-budget lines at 1, 2, 4, 8 and so on, and the connection stays open. After about 5 seconds, a text offer on the same socket reaches the other tab.
- The same with 50 text and 100 binary messages mixed: about 100 pass in total. This is what tells one shared budget from two separate ones.
- With `HOST` changed to `[::1]` for this check only: a `curl` upgrade request with no `Origin` gets a 403 and one "not an IPv4 address (1 so far)" line, with no address and no peer ID. Then change `HOST` back.
- A `curl` upgrade request with a foreign `Origin` still gets a 403.
- Two tabs still see each other join and leave.

## Owner steps

1. Review and approve this spec. Approved 2026-12-24.
2. After the build and `/review-loop`: read the briefing, commit on the `relay-follow-ups` branch, and open a pull request to `develop`.
