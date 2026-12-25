# Split the repo into a workspace with `crabshare-core`

**Tier:** 2. It adds a crate and changes how the repo builds. It isn't tier 3: the new crate is empty, so no hashing, content ID or verification changes, and the server's behaviour stays the same.
**Systems:** dependencies (teach-me: `Cargo.toml`, `Cargo.lock`), harness-files (teach-me: `AGENTS.md`, the cards), and a new content-integrity card (teach-me).
**Why:** Hashing, the Merkle tree and chunk verification must run in the browser as well as in native tests (D10), so they need a crate of their own, free of tokio and axum. Today the repo is one crate, the server, so there is nowhere to put that code. This change makes the place and nothing else.

## Decisions

### 1. The server stays at the repo root

- **Options:** (a) keep the server where it is and add a `crabshare-core/` folder next to `src/`; (b) move the server into its own folder, so the root holds only the workspace file.
- **Chosen:** (a). Two crates don't need more structure. (b) moves every source file, which breaks the paths in the system cards, `AGENTS.md` and `docs/DECISIONS.md`, and makes file history harder to follow, with no change in what gets built.
- **Name:** the server crate stays `crabshare`. D10 calls it `server`, but renaming it would rename the program and change the names in its log lines. D10 gets a line saying so.
- **Still uncertain:** nothing. (b) stays possible if more crates arrive.

### 2. The usual commands cover both crates

- **Options:** (a) list both crates in `default-members`, so plain `cargo test` and `cargo clippy` check both; (b) add `--workspace` to every command in CI, the Stop hook and the docs.
- **Chosen:** (a). It is one line in one file, and no command changes. Tried in a scratch copy with deliberate mistakes in the new crate: with the line, lints and tests catch them. Without it, both skip the new crate and still pass.
- **Still uncertain:** nothing.

### 3. The two crates stay separate

- **Chosen:** the server doesn't depend on `crabshare-core`. File hashes never reach the server (D10), so it has no use for the crate. `crabshare-core` starts with no dependencies, and is marked `publish = false` so it can't be published by accident before it has its final name.
- **Still uncertain:** whether CI should also build it for the browser. That needs an extra Rust target in `rust-toolchain.toml`, and proves nothing while the crate is empty. Decide when its first dependency is added.

### 4. The content-integrity card is written now

- **Options:** (a) now; (b) with the first hashing code.
- **Chosen:** (a). `docs/systems/README.md` plans it for when the crate exists, and this way the first hashing change already has a reviewer.
- **Still uncertain:** its list of failures will grow once there is code.

## How it could go wrong

**dependencies**
- `Cargo.lock` changes more than it should. Caught by `scripts/deps-check.sh`: the only new entry is `crabshare-core` itself.
- Git worktrees kept inside the repo, in `.claude/worktrees/`, stop building, because cargo finds the new workspace above them. Seen in the scratch copy. Fixed by an `exclude` line, and checked in one of the existing worktrees.

**harness-files**
- The checks skip the new crate without saying so. Caught by the deliberate-mistake test below.
- The new card never wakes. Caught by running `scripts/systems-touched.sh`.

**content-integrity**
- The crate gains a server or async dependency and can't be built for the browser. The card's reviewer checks for it, and the dependencies card wakes on `crabshare-core/Cargo.toml`.

## Changes

**`Cargo.toml`**
- `[workspace]`: member `crabshare-core`, `default-members` with both crates, `exclude` for `.claude/worktrees`.
- Edition, license and the Clippy rules move to shared workspace settings, which both crates use. The rules themselves don't change.

**`crabshare-core/Cargo.toml`** (new)
- Version 0.1.0, `publish = false`, the shared settings, no dependencies.

**`crabshare-core/src/lib.rs`** (new)
- A comment saying what the crate is for and what it must not depend on. No code.

**`Cargo.lock`**
- One new entry, `crabshare-core`.

**`docs/systems/content-integrity.md`** (new), and its row in `docs/systems/README.md` and `AGENTS.md`
- Owns `crabshare-core/`. Setting: teach-me.
- Question: could a damaged, incomplete or swapped file be accepted as correct?
- Invariants: file hashes and Merkle roots never go through signaling; the server doesn't depend on this crate; the crate has no async runtime or server dependency; a chunk is accepted only after its check passes.

**`docs/DECISIONS.md`**
- D10: the split is done, the server stays at the root as `crabshare`, and why.

**`AGENTS.md`**
- `crabshare-core/` in "Where things live", and D10's "not built yet" note updated: the crate exists but is empty.

**`docs/ROADMAP.md`**
- Tick "Workspace split".

## Testing

- All existing tests pass, and the server starts and serves the page with `cargo run` from the repo root.
- In a scratch copy, a formatting slip, an `unwrap()` and a failing test in `crabshare-core` each make the plain commands fail.
- `cargo tree` shows no link between the two crates.
- An existing worktree in `.claude/worktrees/` still builds.
- `scripts/systems-touched.sh` lists the new card, and `scripts/doc-refs-check.py` passes.
- Not checked here: building for the browser (decision 3).

## Owner steps

1. Review and approve this spec. Approved 2026-12-25.
2. After the build and `/review-loop`, commit and open a pull request to `develop`.
