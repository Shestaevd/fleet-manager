use crate::{hash_password, verify_password};

#[test]
fn a_password_matches_only_its_own_hash_and_every_hash_has_its_own_salt() {
    let hash: Vec<u8> = hash_password(b"correct horse").unwrap();
    assert!(hash.starts_with(b"$argon2id$"));
    assert!(verify_password(b"correct horse", &hash));
    assert!(!verify_password(b"wrong", &hash));
    assert!(!verify_password(b"correct horse", b"not a hash"));
    assert!(!verify_password(b"correct horse", &[0xff, 0xfe]));
    assert_ne!(hash, hash_password(b"correct horse").unwrap());
}
