//! `ContentId`: a fingerprint that remembers which hasher made it.

use std::fmt;

use derive_where::derive_where;

use crate::hasher::Hasher;

/// The fingerprint of some content, tied to the hasher that made it.
///
/// Two IDs from the same hasher can be compared:
///
/// ```
/// use crabshare_core::{Blake3, ContentId, Sha256};
///
/// let left = ContentId::<Sha256>::of(b"abc");
/// let right = ContentId::<Sha256>::of(b"abc");
/// assert!(left == right);
///
/// let left = ContentId::<Blake3>::of(b"abc");
/// let right = ContentId::<Blake3>::of(b"abc");
/// assert!(left == right);
/// ```
///
/// IDs from different hashers can't, and trying doesn't compile:
///
/// ```compile_fail
/// use crabshare_core::{Blake3, ContentId, Sha256};
///
/// let left = ContentId::<Sha256>::of(b"abc");
/// let right = ContentId::<Blake3>::of(b"abc");
/// assert!(left == right);
/// ```
// using derive_where because `derive` would also ask the hasher itself to be copyable and comparable.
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

impl<H: Hasher> fmt::Display for ContentId<H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:", H::NAME)?;
        for byte in self.fingerprint.as_ref() {
            write!(f, "{:02x}", byte)?;
        }
        Ok(())
    }
}

// Shows the same text as `Display`, so a failing test prints a readable ID.
impl<H: Hasher> fmt::Debug for ContentId<H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests;
