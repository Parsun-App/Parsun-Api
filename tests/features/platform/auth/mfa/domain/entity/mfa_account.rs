use app::features::platform::auth::mfa::domain::entity::mfa_account::MfaAccount;

#[test]
fn new_starts_disabled_with_clean_state() {
    let account = MfaAccount::new("subject-1".to_owned());

    assert_eq!(account.subject_id, "subject-1");
    assert!(!account.enabled);
    assert_eq!(account.secret, None);
    assert_eq!(account.setup_expires_at, None);
    assert_eq!(account.last_step, -1);
    assert!(account.recovery_hashes.is_empty());
    assert_eq!(account.challenge_hash, None);
    assert_eq!(account.challenge_expires_at, None);
    assert_eq!(account.failures, 0);
    assert_eq!(account.locked_until, None);
}
