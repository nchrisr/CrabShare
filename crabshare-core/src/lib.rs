//! File verification for CrabShare: content hashing, the Merkle tree, and the chunk format.
//!
//! This runs in the browser, compiled to WebAssembly, and in native tests, so it must not
//! depend on an async runtime or on any server crate. The server never uses it, because
//! file hashes must not reach the server.

mod hasher;
pub use hasher::{Blake3, Hasher, Sha256};
