# Merkle tree in `crabshare-core`

**Tier:** 3, item 5: Merkle trees, content IDs and chunk verification.
**Systems:** content-integrity (teach-me), harness-files (teach-me: `AGENTS.md` and two system cards), privacy-and-logging (teach-me: one rule names more values).
**Why:** A single hash of a whole file can only be checked once the last byte has arrived, and a failure doesn't say which part is bad. With a Merkle tree, a receiver can check each chunk as it arrives, ask again for only the bad ones, and later resume a dropped transfer. This change builds the tree from chunk fingerprints, makes a proof for one chunk, and checks a chunk against a file's ID. Nothing in the app uses it yet. The WebAssembly bridge, reading IDs and proofs from bytes, reading files, sending and resuming are left out.

Words used below: a **fingerprint** is a hash result. The **top** is the last fingerprint left when the tree is built. The **file ID** is made from the top (decision 4), and is the one value a receiver has to trust.

## Decisions

### 1. Chunks are 64 KiB, fixed

- **Options:** (a) one fixed size; (b) the sender chooses; (c) the size grows with the file.
- **Chosen:** (a), 65,536 bytes. Only the last chunk may be shorter. With one size, the same file always gets the same ID, and there is no size to send or to lie about. A 5 GB file has about 80,000 chunks, a tree of about 5 MB in memory, and proofs of 17 fingerprints (544 bytes, under 1% extra).
- **Still uncertain:** a chunk plus its proof is slightly more than 64 KiB, which some browsers may not take as one DataChannel message. File sharing (Milestone 6) may split a chunk over several messages. That doesn't change the tree. Changing the size later changes the ID of every file longer than one chunk, which is harmless until a version is released.

### 2. An odd one out is carried up unchanged

- **Options:** (a) pair it with a copy of itself; (b) carry it up to the next level as it is.
- **Chosen:** (b). With (a), a file with chunks 1, 2, 3 and a file with chunks 1, 2, 3, 3 get the same top. Bitcoin had this flaw (CVE-2012-2459). (b) builds the same tree as RFC 6962, the Certificate Transparency standard, so published answers exist to test against ([Google's test data](https://github.com/transparency-dev/merkle/blob/main/testonly/constants.go)).

### 3. Each kind of hash starts with its own marker byte

- **Options:** (a) no markers; (b) one byte in front: `0x00` for a chunk, `0x01` for a pair, `0x02` for a file ID.
- **Chosen:** (b). With (a), the 64 bytes of a pair could be passed off as a 64-byte chunk with the same fingerprint. The first two markers are the ones RFC 6962 uses.
- **In the types:** a chunk's fingerprint has its own type, so a plain hash without the marker can't be put in a tree by mistake.

### 4. A file's ID comes from its tree, and includes the number of chunks

- **Options:** (a) the hash of the file's bytes, with the top sent next to it; (b) the top alone; (c) a hash of the marker, the number of chunks and the top.
- **Chosen:** (c). With (a), the ID can't check a single chunk, and nothing ties the two values together until the whole file has arrived. (b) has a gap: the top doesn't fix how many chunks there are. In a trial of trees up to 33 chunks, a wrong count made genuine chunks pass in the wrong place: chunk 2 of a 2-chunk file passed as chunk 3 of a 3-chunk file. With (c), the same trial let none through.
- **Its own type:** `FileId<H>`, separate from `ContentId<H>`, which stays the plain hash of some bytes. The same file gives different values for the two, so comparing them shouldn't compile.
- **Cost:** a file ID can't be compared with the output of a tool like `sha256sum`.

### 5. The receiver says which position it is checking, not the proof

- **Options:** (a) the proof lists "left" or "right" for each part; (b) the proof is only the list of fingerprints, and the check works out the sides from the position and the number of chunks.
- **Chosen:** (b). The receiver passes in the position it is about to write to. A genuine chunk sent for the wrong position fails, and so does a proof with a part missing or left over.

### 6. The number of chunks is checked before any chunk

- **The problem:** the sender says how many chunks there are. If it says 0 for a real file, a receiver that loops over the chunks checks nothing, and accepts an empty file. If it gives any other wrong number, every honest chunk looks damaged, and the receiver asks for them forever.
- **Options:** (a) leave the number unchecked until the first chunk passes, and document the risk; (b) check it first, as its own step.
- **Chosen:** (b). The sender sends the number and the top. The receiver hashes them and compares the result with the file ID it trusts. If they match, it gets a `ConfirmedFile`, and only that can check chunks. It costs one more fingerprint per file.

### 7. An empty file is one empty chunk

- **Options:** (a) no chunks, with a special top; (b) one chunk of zero bytes.
- **Chosen:** (b). Every file then has at least one chunk and goes through the same check, and a count of 0 is always wrong. Building a tree from no fingerprints returns `None`.

### 8. The check covers length too, and says why it refused

- **Options:** (a) return true or false; (b) return a `Result` with the reason.
- **Chosen:** (b). In Rust, ignoring a `Result` gives a warning, and CI turns warnings into errors. JavaScript has no such warning, so the WebAssembly bridge must throw when a check fails.
- **Length:** every chunk but the last must be exactly 64 KiB. The last must be 1 to 65,536 bytes, or 0 only when it is the file's only chunk. Without this, a dishonest sender could build a tree with a short chunk in the middle, and a receiver that places chunks by position would write a file with a hole in it.
- **Accepted cost:** the tree sees only fingerprints, so a sender that cuts a file wrongly gets no error. Every receiver refuses its chunks. Remembering each chunk's length would catch it sooner, but adds a second length check to guard against a mistake that already fails safely.

### 9. Still no default hash

- **Options:** (a) pick SHA-256 or BLAKE3 now; (b) wait for the WebAssembly build and measure in a browser.
- **Chosen:** (b). The tree works with any `Hasher`, so nothing here depends on the answer.

## How it could go wrong

**content-integrity**
- A chunk is accepted in the wrong place, or a false number of chunks is accepted. Caught by a test that tries every wrong position and count for trees of 1 to 33 chunks.
- The tree is built wrongly for some sizes, most likely where a level has an odd number. Caught by the published answers for 1 to 8 chunks, and by checking every honest proof up to 33 chunks. Building and checking could share a mistake, so the published answers matter most.
- A sender cuts a file into chunks of the wrong size. Every receiver refuses them (decision 8). The rule is in the documentation of `ChunkFingerprint::of`.

What this doesn't protect against:
- Whoever supplies the file ID decides what counts as genuine. How a receiver comes to trust an ID is a question for file sharing and pairing.
- A receiver that stops early. It must count a file as complete only when every position has passed. That belongs to file sharing (Milestone 6).

**privacy-and-logging**
- A file ID, a chunk fingerprint or a proof is later sent through the server, which would show who shares what. Today's rule names only file hashes and Merkle roots. Caught by naming the new values in the rule, and by widening the pattern that wakes the content-integrity reviewer.

**harness-files**
- `AGENTS.md` or the card describes checks that don't exist, and a reviewer relies on them. Caught by updating both in this change and by the reviewer.

## Changes

**`crabshare-core/src/merkle_tree.rs`** (new)

```rust
pub const CHUNK_SIZE: usize = 64 * 1024;

pub struct ChunkFingerprint<H: Hasher> { /* private */ }
impl<H: Hasher> ChunkFingerprint<H> {
    pub fn of(chunk: &[u8]) -> Self;
}

pub struct MerkleTree<H: Hasher> { /* private: every level, chunks first */ }
impl<H: Hasher> MerkleTree<H> {
    pub fn from_chunks(chunks: &[ChunkFingerprint<H>]) -> Option<Self>;
    pub fn chunk_count(&self) -> u64;
    pub fn top(&self) -> TreeTop<H>;
    pub fn file_id(&self) -> FileId<H>;
    pub fn proof(&self, position: u64) -> Option<MerkleProof<H>>;
}

pub struct TreeTop<H: Hasher> { /* private */ }

pub struct MerkleProof<H: Hasher> { /* private: fingerprints, lowest level first */ }

pub struct FileId<H: Hasher> { /* private */ }
impl<H: Hasher> FileId<H> {
    pub fn confirm(&self, chunk_count: u64, top: TreeTop<H>) -> Option<ConfirmedFile<H>>;
}

pub struct ConfirmedFile<H: Hasher> { /* private: chunk count and top */ }
impl<H: Hasher> ConfirmedFile<H> {
    pub fn chunk_count(&self) -> u64;
    pub fn check_chunk(
        &self,
        position: u64,
        chunk: &[u8],
        proof: &MerkleProof<H>,
    ) -> Result<(), ChunkError>;
}

pub enum ChunkError {
    WrongPosition, // not below the number of chunks
    WrongLength,   // not the length a chunk at this position must have
    WrongProof,    // parts missing or left over, or the result isn't this file's top
}
```

What gets hashed, in order:

| Fingerprint | Bytes |
|---|---|
| chunk | `0x00`, the chunk |
| pair | `0x01`, left, right |
| file ID | `0x02`, number of chunks as 8 bytes with the largest first, top |

- Positions start at 0. `from_chunks` returns `None` for an empty list. `proof` returns `None` for a position that isn't in the tree.
- A tree with one chunk has that chunk's fingerprint as its top, and an empty proof.
- `confirm` returns `None` when the count is 0, or when the count and top don't give this ID.
- Counts and positions are `u64`, not `usize`, which is only 32 bits in a browser. The WebAssembly bridge must refuse a number that doesn't fit, never shorten it.
- `check_chunk` checks position, then length, then proof. It never panics, whatever it is given, and does no more hashing than the number of chunks calls for, however long the proof is. Halving a level's size rounds up without overflowing, even at `u64::MAX`.
- `ChunkFingerprint`, `TreeTop` and `FileId` can be copied, compared and printed for debugging. `ChunkError` can be compared and printed for debugging. A text form of `FileId` for people comes when something shows one.

**`crabshare-core/src/hasher.rs`**
- A comment on `Output`: every result of one hasher must have the same length. Otherwise the line between left and right in a pair would be unclear. Both hashers already do this.

**`crabshare-core/src/lib.rs`**
- The new module, with its public names available from the crate root.

**`crabshare-core/src/merkle_tree/tests.rs`** (new)
- The tests below.

**`docs/systems/content-integrity.md`, `docs/systems/privacy-and-logging.md`, `AGENTS.md`, `docs/DECISIONS.md` (D10), `docs/ROADMAP.md`**
- The crate now builds trees and checks chunks. The content-integrity card gains three invariants: the number of chunks is confirmed against the file ID before any chunk, the receiver supplies the position, and chunk lengths are checked. Decisions 1 to 9 in short. "Merkle tree" ticked.
- The rule about what never goes through signaling also names file IDs, chunk fingerprints and proofs, everywhere it appears. The content-integrity card's `watch` pattern matches the new names, in Rust and JavaScript spelling.

## Testing

- The top matches the published answers from decision 2 for 1 to 8 chunks, with SHA-256. These were reproduced in a separate Python trial of the same rules.
- One file ID worked out by that trial, not by this code, for a fixed input. It pins the marker, the count and their order.
- For 1 to 33 chunks, with both hashers: every honest proof passes, and every wrong position fails, and `confirm` refuses every wrong count, including 0. The chunk part uses a private step below the length check, so the chunks can be tiny.
- Through `check_chunk`, with real 64 KiB chunks and a short last one: honest chunks pass. One changed byte, a changed, missing, extra or reordered proof part, and another file's chunk each fail with `WrongProof`. `confirm` refuses another file's top.
- Lengths: a short middle chunk, a chunk one byte too long, and an empty last chunk of a longer file each fail with `WrongLength`, even when the tree was built from them. A last chunk of exactly 64 KiB passes.
- An empty file: its one empty chunk passes, and any other chunk fails.
- Chunks 1, 2, 3 and chunks 1, 2, 3, 3 give different IDs. A pair's bytes given as a chunk don't give that pair's fingerprint, with the marker (65 bytes) or without it (64 bytes).
- The private step gets a count of `u64::MAX`, the first and last positions, and proofs of 0, 64 and 65 parts. It refuses them without panicking. Going through `check_chunk` could stop at the length check and never reach the arithmetic.
- `compile_fail` documentation tests, each with a twin that compiles: a `FileId` can't be compared with a `ContentId`, nor with a `FileId` from another hasher.
- Not checked here: running in a browser, where `usize` is 32 bits (CI proves only that it builds), speed, very large files, and calling any of this from JavaScript.

## Owner steps

1. Review and approve this spec.
2. After the build and `/review-loop`, commit and open a pull request to `develop`. Check that CI passes.
