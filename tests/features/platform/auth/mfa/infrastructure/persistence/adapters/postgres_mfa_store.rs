use app::features::platform::auth::mfa::application::ports::out::mfa_store::MfaStore;
use app::features::platform::auth::mfa::infrastructure::persistence::adapters::postgres_mfa_store::PostgresMfaStore;
use laravel::testing::prelude::*;
use uuid::Uuid;

#[laravel::test]
async fn finds_and_saves_existing_account(_app: Application) {
    let store = PostgresMfaStore::new();
    let subject_id = Uuid::new_v4().to_string();

    assert!(store.find(&subject_id).await.expect("find").is_none());

    // The current schema requires recovery_hashes NOT NULL without a default,
    // so the lock insert fails before conflict resolution.
    assert!(store.lock(&subject_id).await.is_err());

    laravel::db::query!("INSERT INTO auth_mfa (subject_id, recovery_hashes) VALUES ({subject_id}, 'seed')")
        .insert()
        .await
        .expect("seed mfa row");

    assert!(store.lock(&subject_id).await.is_err());

    let mut account = store.find(&subject_id).await.expect("find").expect("account");
    assert_eq!(account.subject_id, subject_id);
    assert!(!account.enabled);
    assert_eq!(account.last_step, -1);
    assert_eq!(account.recovery_hashes, vec!["seed".to_owned()]);

    let challenge_hash = format!("challenge-{}", Uuid::new_v4());
    account.enabled = true;
    account.secret = Some("SECRET".into());
    account.setup_expires_at = Some(1_900_000_000);
    account.last_step = 12;
    account.recovery_hashes = vec!["hash-1".into(), "hash-2".into()];
    account.challenge_hash = Some(challenge_hash.clone());
    account.challenge_expires_at = Some(1_900_000_300);
    account.failures = 2;
    account.locked_until = Some(1_900_000_100);
    store.save(&account).await.expect("saved");

    let loaded = store.find(&subject_id).await.expect("find").expect("account");
    assert!(loaded.enabled);
    assert_eq!(loaded.secret.as_deref(), Some("SECRET"));
    assert_eq!(loaded.setup_expires_at, Some(1_900_000_000));
    assert_eq!(loaded.last_step, 12);
    assert_eq!(loaded.recovery_hashes, vec!["hash-1".to_owned(), "hash-2".to_owned()]);
    assert_eq!(loaded.challenge_hash.as_deref(), Some(challenge_hash.as_str()));
    assert_eq!(loaded.challenge_expires_at, Some(1_900_000_300));
    assert_eq!(loaded.failures, 2);
    assert_eq!(loaded.locked_until, Some(1_900_000_100));

    let by_challenge = store
        .lock_by_challenge(&challenge_hash)
        .await
        .expect("query")
        .expect("account");
    assert_eq!(by_challenge.subject_id, subject_id);

    let missing = store
        .lock_by_challenge(&format!("missing-{}", Uuid::new_v4()))
        .await
        .expect("query");
    assert!(missing.is_none());

    let mut invalid = loaded;
    invalid.recovery_hashes.clear();
    assert!(store.save(&invalid).await.is_err());
}
