use app::features::platform::auth::user::verification::domain::services::verification_tokens;

#[test]
fn generates_distinct_non_empty_tokens() {
    let first = verification_tokens::generate();
    let second = verification_tokens::generate();

    assert!(!first.is_empty());
    assert_eq!(first.len(), 64);
    assert_ne!(first, second);
}

#[test]
fn hash_is_deterministic_hex_and_sensitive_to_input() {
    let first = verification_tokens::hash("token-value");
    let again = verification_tokens::hash("token-value");
    let other = verification_tokens::hash("other-value");

    assert_eq!(first, again);
    assert_eq!(first.len(), 64);
    assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(first, other);
}
