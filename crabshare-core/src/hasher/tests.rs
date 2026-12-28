//! Checks both hashers against published answers.

use super::{Blake3, Hasher, Sha256};

/// The input the official BLAKE3 test vectors use: 0 to 250, repeated up to the length.
fn blake3_test_input(length: usize) -> Vec<u8> {
    (0..=250).cycle().take(length).collect()
}

fn to_hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    for byte in bytes {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

/// Hashes the input piece by piece, with an empty piece after each one.
fn hash_in_pieces<H: Hasher>(input: &[u8], piece_size: usize) -> H::Output {
    let mut hasher = H::new();
    for piece in input.chunks(piece_size) {
        hasher.update(piece);
        hasher.update(b"");
    }
    hasher.finalize()
}

#[test]
fn sha256_matches_published_answers() {
    assert_eq!(
        to_hex(&Sha256::hash(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        to_hex(&Sha256::hash(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

/// Above 1,024 bytes BLAKE3 splits its input and combines the parts, so two of these are longer.
#[test]
fn blake3_matches_published_answers() {
    assert_eq!(
        to_hex(&Blake3::hash(b"")),
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );
    assert_eq!(
        to_hex(&Blake3::hash(&blake3_test_input(1025))),
        "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444"
    );
    assert_eq!(
        to_hex(&Blake3::hash(&blake3_test_input(8193))),
        "bab6c09cb8ce8cf459261398d2e7aef35700bf488116ceb94a36d0f5f1b7bc3b"
    );
}

#[test]
fn how_the_input_is_split_does_not_matter() {
    let input = blake3_test_input(3000);
    for piece_size in [1, 77, 1000] {
        assert_eq!(
            hash_in_pieces::<Sha256>(&input, piece_size),
            Sha256::hash(&input)
        );
        assert_eq!(
            hash_in_pieces::<Blake3>(&input, piece_size),
            Blake3::hash(&input)
        );
    }
}
