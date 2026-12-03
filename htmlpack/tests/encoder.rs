// local
use histos::encoder::hash_encode;

// FIPS 180-2 / NIST SHA-256 reference digests. hash_encode output is the
// IndexedDB cache key in core.js, so it must stay lowercase 64-char hex.
#[test]
fn hash_encode_matches_sha256_reference_vectors() {
    let cases: [(&[u8], &str); 3] = [
        (b"", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        (b"abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        (b"hello", "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"),
    ];
    for (input, expected) in cases {
        assert_eq!(hash_encode(input), expected);
    }
}
