use crate::content_id::ContentId;
use crate::hasher::{Blake3, Hasher, Sha256};

// The published answers for "abc". Both contain a byte below 16, whose leading zero must be kept.
const SHA256_ABC: &str = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const BLAKE3_ABC: &str = "blake3:6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85";

#[test]
fn same_bytes_give_equal_ids() {
    assert_eq!(
        ContentId::<Sha256>::of(b"abc"),
        ContentId::<Sha256>::of(b"abc")
    );
    assert_eq!(
        ContentId::<Blake3>::of(b"abc"),
        ContentId::<Blake3>::of(b"abc")
    );
}

#[test]
fn different_bytes_give_different_ids() {
    assert_ne!(
        ContentId::<Sha256>::of(b"abc"),
        ContentId::<Sha256>::of(b"abd")
    );
    assert_ne!(
        ContentId::<Blake3>::of(b"abc"),
        ContentId::<Blake3>::of(b"abd")
    );
}

#[test]
fn hashing_piece_by_piece_gives_the_same_id() {
    let mut hasher = Sha256::new();
    hasher.update(b"a");
    hasher.update(b"bc");
    assert_eq!(
        ContentId::from_hasher(hasher),
        ContentId::<Sha256>::of(b"abc")
    );
}

#[test]
fn fingerprint_is_the_hashers_output() {
    let id = ContentId::<Sha256>::of(b"abc");
    assert_eq!(id.fingerprint(), &Sha256::hash(b"abc"));
}

#[test]
fn a_copied_id_leaves_the_original_usable() {
    let original = ContentId::<Sha256>::of(b"abc");
    let copy = original;
    assert_eq!(original, copy);
}

#[test]
fn text_form_is_the_hash_name_then_lowercase_hex() {
    let sha256_id = ContentId::<Sha256>::of(b"abc");
    let blake3_id = ContentId::<Blake3>::of(b"abc");
    assert_eq!(format!("{sha256_id}"), SHA256_ABC);
    assert_eq!(format!("{blake3_id}"), BLAKE3_ABC);
    assert_eq!(format!("{sha256_id:?}"), SHA256_ABC);
}
