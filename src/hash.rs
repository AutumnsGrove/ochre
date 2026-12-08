//! SHA-256, as lowercase hex. Every hash in the log is produced here so they all look the same
//! and can all be checked with `shasum -a 256`.

use sha2::{Digest, Sha256};

/// Hash a sequence of byte chunks as if they were one string.
///
/// Taking chunks rather than one slice lets a caller hash a header and a big pixel buffer
/// without first copying them into a single `Vec`.
pub fn sha256_hex(chunks: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    for chunk in chunks {
        hasher.update(chunk);
    }
    // `finalize` consumes the hasher (it is moved, so it cannot be reused by mistake).
    // Hex is written by hand: the 0.11 output type is an `Array`, and a formatting impl on it
    // is not something this code should quietly depend on.
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_published_vector_for_hello_world() {
        assert_eq!(
            sha256_hex(&[b"hello world"]),
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
    }

    #[test]
    fn chunks_hash_the_same_as_the_whole() {
        assert_eq!(
            sha256_hex(&[b"hello ", b"world"]),
            sha256_hex(&[b"hello world"])
        );
    }
}
