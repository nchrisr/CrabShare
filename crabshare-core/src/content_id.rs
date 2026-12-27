//! `ContentId`: a fingerprint that remembers which hasher made it.

use derive_where::derive_where;

use crate::hasher::Hasher;

// `derive` would also ask the hasher itself to be copyable and comparable.
#[derive_where(Clone, Copy, PartialEq, Eq)]
pub struct ContentId<H: Hasher> {
    fingerprint: H::Output,
}

impl<H: Hasher> ContentId<H> {
    pub fn of(bytes: &[u8]) -> Self {
        Self {
            fingerprint: H::hash(bytes),
        }
    }

    pub fn from_hasher(hasher: H) -> Self {
        Self {
            fingerprint: hasher.finalize(),
        }
    }

    pub fn fingerprint(&self) -> &H::Output {
        &self.fingerprint
    }
}
