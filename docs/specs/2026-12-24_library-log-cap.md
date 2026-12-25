# Keep client data out of library logs

**Tier:** 3. It changes what the server logs (tier 3 item 1).
**Systems:** privacy-and-logging (teach-me), harness-files (teach-me, for one line in `AGENTS.md` and a card), and the cards that own `src/main.rs` (its startup code moves).
**Why:** D9 says SDP, ICE candidates and other client text are never logged. Our own log lines follow that, but the libraries' lines don't, and `RUST_LOG` turns those on too. Tested by sending marker text through the server:

| `RUST_LOG` | What a library writes |
|---|---|
| `info` (default) | nothing private |
| `debug` | tungstenite: the reason text a client sends when it closes |
| `trace` | tungstenite: every message in and out, SDP included. `axum::serve`: each client's address and port |

Only someone running the server with detailed logging is affected, but that is when they are debugging connections, and logs get pasted into bug reports.

## Decisions

### 1. Only CrabShare's own lines may go below info

- **Options:** (a) cap the libraries known to leak (tungstenite, tokio-tungstenite, axum) at info; (b) cap every library at info, and let only `crabshare` log at debug and trace; (c) document the risk.
- **Chosen:** (b). With (a), a new or updated library leaks until someone notices. With (b), a library is quiet unless we choose otherwise. Library info, warn and error lines still appear, and `RUST_LOG` works as before for our own code.
- **Cost:** nobody can turn on a library's debug lines without editing the source. That is the point, and rarely needed.
- **Still uncertain:** a library could one day put client data in an info, warn or error line. The dependencies card's review of upgrades is the only check on that.

### 2. The cap is a separate filter that `RUST_LOG` can't override

- **Options:** (a) add `tungstenite=info` style directives to the `RUST_LOG` filter; (b) a second filter that both must agree with.
- **Chosen:** (b). In (a), a more specific setting such as `RUST_LOG=tungstenite::protocol=trace` wins over ours. The filter decides in its `enabled` step, where a line bridged from the older `log` crate still carries its real library name; later steps see only `log`.
- **Still uncertain:** nothing.

### 3. D9 names two more things that are never logged

- **Chosen:** add "a client's full address or port" and "WebSocket close reasons" to D9's "Never" list. Subnet keys stay allowed. D9 is settled, so this wording needs the owner's explicit yes.
- **Still uncertain:** nothing.

## How it could go wrong

**privacy-and-logging**
- The filter misses tungstenite, because it logs through the older `log` crate and reaches ours through a bridge. Caught by the automated test that drives the real tungstenite.
- A name that only starts the same, such as `crabshare_other`, counts as ours. Caught by a unit test.

**Cards that own `src/main.rs`**
- Our own debug lines disappear. For example after a crate rename (D10 plans one). Caught by taking the name from the crate at compile time, and by a test that logs with a plain `tracing::debug!`.

## Changes

**`src/logging.rs`** (new)
- `pub fn init()`: sets up logging from `RUST_LOG`, default info, with the cap. Replaces the block in `main`.
- `fn may_log(target: &str, level: &Level) -> bool`: true at info and above; below that, only when the target is this crate (`env!("CARGO_CRATE_NAME")`) or a module in it.

**`src/main.rs`**
- Calls `logging::init()`.

**`docs/DECISIONS.md`**
- D9: libraries log at info and above only, whatever `RUST_LOG` says, and why.

**`docs/systems/privacy-and-logging.md`**
- Owns `src/logging.rs`; the rule becomes an invariant. New watch patterns for a second subscriber setup and for `println!`, `eprintln!` and `dbg!`, which bypass the cap.

**`AGENTS.md`**
- `src/logging.rs` in "Where things live", and a note that `RUST_LOG` below info affects CrabShare's own lines only.

## Testing

**Unit tests** in `src/logging.rs`
- `may_log`: our debug and trace pass; `tungstenite::protocol`, `axum::serve` and `crabshare_other` pass at info and not below.
- The real subscriber, writing to a buffer with `RUST_LOG` text `trace,tungstenite::protocol=trace`, while the real tungstenite handles a message over an in-memory stream: a plain `tracing::debug!` of ours is there, and no library line below info is.
- A control: the same run without the cap does show tungstenite's lines, so the test can't pass because nothing was captured.

**By hand**
- Two clients exchange an offer at info, debug, trace and `tungstenite::protocol=trace`: no library line below info at any level (searching for marker text alone isn't enough, since some lines print payloads as hex), and our own debug lines still show.

## Owner steps

1. Review and approve this spec. Approved 2026-12-24, with the additions to D9.
2. After the build and `/review-loop`, commit and open a pull request to `develop`.
