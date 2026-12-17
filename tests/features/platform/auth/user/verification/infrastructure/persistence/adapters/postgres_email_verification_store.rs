use app::features::platform::auth::user::verification::application::ports::out::email_verification_store::EmailVerificationStore;
use app::features::platform::auth::user::verification::domain::entity::verification_token::VerificationToken;
use app::features::platform::auth::user::verification::domain::services::verification_tokens;
use app::features::platform::auth::user::verification::infrastructure::persistence::adapters::postgres_email_verification_store::PostgresEmailVerificationStore;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::operator_id;

#[laravel::test]
async fn creates_finds_invalidates_and_marks_tokens_used(_app: Application) {
    let store = PostgresEmailVerificationStore::new();
    let user_id = operator_id();

    assert!(
        store
            .find_by_hash(&verification_tokens::hash("missing"))
            .await
            .expect("query")
            .is_none()
    );

    let first_raw = format!("token-{}", Uuid::new_v4());
    let first = VerificationToken {
        id: Uuid::new_v4(),
        user_id,
        token_hash: verification_tokens::hash(&first_raw),
        expired: false,
        used: false,
    };
    store.create(&first, 86_400).await.expect("created");
    assert!(store.last_issued_epoch(user_id).await.expect("epoch").is_some());

    let found = store
        .find_by_hash(&first.token_hash)
        .await
        .expect("query")
        .expect("token");
    assert_eq!(found.id, first.id);
    assert_eq!(found.user_id, user_id);
    assert!(!found.expired);
    assert!(!found.used);

    let second_raw = format!("token-{}", Uuid::new_v4());
    let second = VerificationToken {
        id: Uuid::new_v4(),
        user_id,
        token_hash: verification_tokens::hash(&second_raw),
        expired: false,
        used: false,
    };
    store.create(&second, 86_400).await.expect("created second");
    store.invalidate_active(user_id).await.expect("invalidated");

    let first_after = store
        .find_by_hash(&first.token_hash)
        .await
        .expect("query")
        .expect("token");
    assert!(first_after.used);
    let second_after = store
        .find_by_hash(&second.token_hash)
        .await
        .expect("query")
        .expect("token");
    assert!(second_after.used);

    let third_raw = format!("token-{}", Uuid::new_v4());
    let third = VerificationToken {
        id: Uuid::new_v4(),
        user_id,
        token_hash: verification_tokens::hash(&third_raw),
        expired: false,
        used: false,
    };
    store.create(&third, 1).await.expect("created third");
    assert!(store.mark_used(third.id).await.expect("first use"));
    assert!(!store.mark_used(third.id).await.expect("second use"));
}

#[laravel::test]
async fn marks_expired_tokens_as_expired(_app: Application) {
    let store = PostgresEmailVerificationStore::new();
    let user_id = operator_id();
    let raw = format!("expired-{}", Uuid::new_v4());
    let token = VerificationToken {
        id: Uuid::new_v4(),
        user_id,
        token_hash: verification_tokens::hash(&raw),
        expired: false,
        used: false,
    };
    store.create(&token, -10).await.expect("created");

    let found = store
        .find_by_hash(&token.token_hash)
        .await
        .expect("query")
        .expect("token");
    assert!(found.expired);
    assert!(!found.used);
}
