---
name: content-integrity
title: Content integrity
involvement: teach-me
owns:
  - 'crabshare-core/*'
watch:
  - 'crabshare[-_]core'
  - '[Mm]erkle|[Cc]ontent_?[Ii]d|([Ff]ile|[Rr]oot|[Cc]hunk)_?[Hh]ash'
---

# Content integrity

**Involvement:** teach-me. People trust that the file they received is the file that was sent. `crabshare-core` is the only thing that checks (D10). Tier 3 item 5.
**The question this card asks of every change:** could a damaged, incomplete or swapped file be accepted as correct?

## Invariants (always true)
- A chunk is accepted only after its check passes.
- File hashes and Merkle roots never go through signaling. They travel only over the DataChannel (D10).
- The server doesn't depend on `crabshare-core`.
- IDs made by different hashers can't be compared: it doesn't compile (D10).
- `crabshare-core` has no async runtime or server dependency, so it can be built for the browser.

## Tripwires (changes that pull you in, even from a trusted area)
- Code outside the crate that uses it, or that handles a file hash, a content ID or a Merkle root.
- The server's `Cargo.toml` naming `crabshare-core` as a dependency.

## How it breaks
- No incidents yet. The crate hashes content and makes content IDs; nothing uses it yet.

## Checks
- **Programs:** the crate's unit tests, which plain `cargo test` runs. They compare both hashers with published answers. CI also builds the crate for the browser. `cargo tree -p crabshare` should not list `crabshare-core`.
- **Reviewer:** what happens with an empty file, a last chunk that is shorter, a missing, repeated or reordered chunk, and a proof for the wrong position? Does every failure reach the caller, instead of being skipped?

## Briefing
What is hashed and in what order, what a receiver checks before it accepts a chunk, and what an attacker who controls the sender could still do.
