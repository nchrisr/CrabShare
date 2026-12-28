# Content hashing in `crabshare-core`

**Tier:** 3, item 5: it adds hashing and content IDs.
**Systems:** content-integrity (teach-me), dependencies (teach-me: three new crates), harness-files (teach-me: a new CI step and `AGENTS.md`).
**Why:** People need to know that the file they received is the file that was sent. Every later step (checking each chunk, the Merkle tree, resuming a transfer) starts from one operation: bytes in, fingerprint out. This change adds that operation and a type that holds the result. Nothing in the app uses it yet. Chunks, the Merkle tree, the WebAssembly bridge and sending an ID to another device are all left out.

## Decisions

### 1. Our own `Hasher` trait, fed piece by piece

- **Options:** (a) one function, all the bytes at once; (b) start, add bytes as often as needed, then finish, plus a one-call shortcut built from those three.
- **Chosen:** (b). A file can be larger than memory. The Merkle tree will also need to hash a short marker and then a chunk, which (a) could only do by copying the chunk. Finishing uses the hasher up, so adding bytes afterwards doesn't compile.
- **Digest type:** each hasher names its own, instead of a fixed 32 bytes, so a later hash whose result isn't 32 bytes still fits.
- **Still uncertain:** whether the Merkle tree needs more from the digest type. Add it then.

### 2. SHA-256 and BLAKE3, from existing crates

- **Options:** (a) SHA-256 only; (b) both; (c) write the algorithms here.
- **Chosen:** (b), from `sha2` and `blake3`. Two real implementations prove the trait isn't shaped around one. (c) is a risk with no gain. SHA-256 is known everywhere and easy to compare with other tools. BLAKE3 is faster: 64 MB took about 55 ms against 370 ms on one Intel Mac, in a throwaway native build. The browser will differ.
- **Still uncertain:** which one CrabShare uses for files. Decide with the Merkle tree or the WebAssembly build, after measuring in a browser. Until then there is no default, and code must name one.

### 3. A `ContentId` remembers which hash made it

- **Options:** (a) a plain 32-byte value; (b) a type tied to its hasher, `ContentId<H>`.
- **Chosen:** (b). SHA-256 and BLAKE3 IDs are both 32 bytes, so with (a) comparing one with the other compiles and quietly says "different". With (b) it doesn't compile. As text, an ID starts with the hash's name: `sha256:ba78...`.
- **Copying and comparing:** written by the `derive-where` crate (added 2026-12-27). Rust's own `derive` would also demand that the hasher be copyable and comparable. By hand it takes four blocks, two of them empty. A plain value with the hash's name in a field would need no crate, but then mixing two hashes compiles.
- **Comparison:** ordinary `==`. IDs aren't secrets, so a constant-time comparison isn't needed. A secret must never be compared this way.
- **Still uncertain:** whether a file's ID will be the hash of its bytes or its Merkle root. Decide with the Merkle tree. Also left for later: reading an ID back from text or bytes, which is only needed once one arrives from another device.

### 4. CI also builds the crate for the browser

- **Options:** (a) yes, now; (b) wait for the WebAssembly build.
- **Chosen:** (a). The workspace split left this until the first dependency, which is now. A crate that can't run in a browser would otherwise go unnoticed until M6.
- **How:** CI adds the browser target itself. `rust-toolchain.toml` stays as it is, so nobody has to download the target to work on the server.
- **Still uncertain:** not tried yet. The target isn't installed on the machine this was written on.

## How it could go wrong

**content-integrity**
- A hasher gives wrong results: it skips a piece, or keeps only the last one. Caught by published test values, and by a test that hashes the same bytes in one piece and in several.
- The two hashers get mixed up, for example `Blake3` calling SHA-256. Caught by the published values, which differ.
- An ID prints wrongly, for example dropping a leading zero from a byte. Caught by a test on the full text of an ID that contains a byte below 16.

**dependencies**
- `sha2` and `blake3` bring about 14 crates in total, and some run code at build time: `blake3`'s build script, which uses `cc`; `constant_time_eq`, which uses the `rustversion` macro; and `cpufeatures`, whose build script asks `rustc` which CPU features it knows. Caught by the stranger check and OSV-Scanner on every new crate. `rustversion` is already in `Cargo.lock` for another reason, so `scripts/deps-check.sh` won't list it as new: check it by name.
- `blake3`'s `pure` feature keeps C and assembly out of the library. On Intel machines, CI included, its build script still runs the C compiler on a small test file to see what it supports. Without a C compiler, it warns and carries on.
- `derive-where` is a procedural macro: it runs on the machine that builds the crate, and leaves nothing of its own in the result. It brings `syn` 3 next to the `syn` 2 already in `Cargo.lock`.
- `sha2` 0.11 sits next to the older `digest` family that `tungstenite` uses, so `Cargo.lock` holds two versions of a few crates. Harmless, but listed so it isn't a surprise.

**harness-files**
- The new CI step fails for a reason unrelated to the change, and blocks merges. It uses the pinned Rust version and `--locked`, so it changes only when we change it.

## Changes

**`crabshare-core/Cargo.toml`**
- `sha2` 0.11.3 without default features, and `blake3` 1.8.9 without default features and with `pure`.
- `derive-where` 1.7.0.

**`Cargo.lock`**
- The new crates.

**`crabshare-core/src/hasher.rs`** (new)

```rust
pub trait Hasher: Sized {
    type Output: AsRef<[u8]> + Copy + Eq + std::fmt::Debug;
    const NAME: &'static str;

    fn new() -> Self;
    fn update(&mut self, bytes: &[u8]);
    fn finalize(self) -> Self::Output;
    fn hash(bytes: &[u8]) -> Self::Output; // provided by the trait, from the three above
}

pub struct Sha256 { /* private */ } // Output = [u8; 32], NAME = "sha256"
pub struct Blake3 { /* private */ } // Output = [u8; 32], NAME = "blake3"
```

- `update` can be called any number of times, including never and with no bytes. Only the bytes and their order matter, not how they were split.
- Nothing here can fail or panic, whatever the bytes are.

**`crabshare-core/src/content_id.rs`** (new)

```rust
pub struct ContentId<H: Hasher> { /* private fingerprint */ }

impl<H: Hasher> ContentId<H> {
    pub fn of(bytes: &[u8]) -> Self;
    pub fn from_hasher(hasher: H) -> Self; // for content hashed piece by piece
    pub fn fingerprint(&self) -> &H::Output;
}
```

- Can be copied, compared, and printed. `Display` gives `<NAME>:<lowercase hex>`, two characters per byte. `Debug` gives the same text.
- These work for every hasher, without asking the hasher itself to be copyable or comparable.

**`crabshare-core/src/lib.rs`**
- The two modules, with their public names available from the crate root.

**`.github/workflows/ci.yml`**
- After the tests: add the `wasm32-unknown-unknown` target, then build `crabshare-core` for it with `--locked`.

**`docs/systems/content-integrity.md`, `docs/systems/harness-files.md`, `AGENTS.md`, `docs/DECISIONS.md` (D10, and the list of CI checks in D11), `docs/ROADMAP.md`**
- The crate is no longer empty, CI runs one more command and downloads one more Rust component, decisions 1 to 4 in short, and "Content hashing" ticked.

## Testing

- Published values for the empty input and `abc`, for both hashers. For BLAKE3, also the official vectors for 1,025 and 8,193 bytes: above 1,024 bytes it splits the input and combines the parts, which shorter tests never reach.
- The same bytes in one piece, in several, and with an empty piece in between give the same digest. The input is longer than 1,024 bytes, and the splits don't fall on multiples of 64.
- Different bytes give different IDs. The same bytes give equal IDs, by `of` and by `from_hasher`.
- The full text of an ID, including a byte below 16.
- A documentation test marked `compile_fail` shows that comparing a SHA-256 ID with a BLAKE3 ID doesn't compile. A twin next to it, with the same imports, compares two SHA-256 IDs and two BLAKE3 IDs. It must compile and pass, so the first can't fail just because of a typo or a missing name.
- `cargo tree -p crabshare` doesn't list `crabshare-core`, `sha2` or `blake3`.
- Not checked here: speed in a browser, or calling the crate from JavaScript. CI proves only that it builds.

## Owner steps

1. Review and approve this spec. Approved 2026-12-25.
2. After the build and `/review-loop`, commit and open a pull request to `develop`. Check that the new CI step passes.
