//! The `Hasher` trait and its implementations. bytes in, fingerprint out.
use std::fmt::Debug;

use sha2::Digest;

// Sized is used to force the implementations of this trait to have their size known at compile time.
pub trait Hasher: Sized {
    type Output: Eq + Copy + Debug + AsRef<[u8]>;
    const NAME: &'static str;
    fn new() -> Self;
    fn update(&mut self, bytes: &[u8]);
    fn finalize(self) -> Self::Output;
    fn hash(bytes: &[u8]) -> Self::Output {
        let mut hasher = Self::new();
        hasher.update(bytes);
        hasher.finalize()
    }
}

pub struct Sha256 {
    state: sha2::Sha256,
}

impl Hasher for Sha256 {
    type Output = [u8; 32];
    const NAME: &'static str = "sha256";

    fn new() -> Self {
        Self {
            state: sha2::Sha256::new(),
        }
    }

    fn update(&mut self, bytes: &[u8]) {
        self.state.update(bytes);
    }

    fn finalize(self) -> Self::Output {
        <[u8; 32]>::from(self.state.finalize())
    }
}

pub struct Blake3 {
    state: blake3::Hasher,
}

impl Hasher for Blake3 {
    type Output = [u8; 32];
    const NAME: &'static str = "blake3";

    fn new() -> Self {
        Self {
            state: blake3::Hasher::new(),
        }
    }

    fn update(&mut self, bytes: &[u8]) {
        self.state.update(bytes);
    }

    fn finalize(self) -> Self::Output {
        <[u8; 32]>::from(self.state.finalize())
    }
}

#[cfg(test)]
mod tests;
