use std::sync::Mutex;

use app::features::platform::auth::user::domain::entity::user::User;
use app::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use app::features::platform::auth::user::verification::application::exceptions::EmailVerificationError;
use app::features::platform::auth::user::verification::application::ports::out::email_verification_store::EmailVerificationStore;
use app::features::platform::auth::user::verification::application::services::email_verification_service::{
    confirm, request_verification, resend,
};
use app::features::platform::auth::user::verification::domain::entity::verification_token::VerificationToken;
use app::features::platform::auth::user::verification::domain::services::verification_tokens;
use uuid::Uuid;

#[derive(Default)]
struct FakeVerificationStore {
    tokens: Mutex<Vec<VerificationToken>>,
    last_issued: Mutex<Option<i64>>,
}

impl FakeVerificationStore {
    fn find(&self, hash: &str) -> Option<VerificationToken> {
        self.tokens
            .lock()
            .expect("lock")
            .iter()
            .find(|token| token.token_hash == hash)
            .cloned()
    }

    fn push(&self, token: VerificationToken) {
        self.tokens.lock().expect("lock").push(token);
    }
}

impl EmailVerificationStore for FakeVerificationStore {
    async fn invalidate_active(&self, user_id: Uuid) -> laravel::Result<()> {
        for token in self.tokens.lock().expect("lock").iter_mut() {
            if token.user_id == user_id {
                token.used = true;
            }
        }
        Ok(())
    }

    async fn create(&self, token: &VerificationToken, _ttl_seconds: i64) -> laravel::Result<()> {
        self.push(token.clone());
        Ok(())
    }

    async fn find_by_hash(&self, token_hash: &str) -> laravel::Result<Option<VerificationToken>> {
        Ok(self.find(token_hash))
    }

    async fn mark_used(&self, id: Uuid) -> laravel::Result<bool> {
        let mut tokens = self.tokens.lock().expect("lock");
        if let Some(token) = tokens.iter_mut().find(|token| token.id == id) {
            if token.used {
                return Ok(false);
            }
            token.used = true;
            return Ok(true);
        }
        Ok(false)
    }

    async fn last_issued_epoch(&self, _user_id: Uuid) -> laravel::Result<Option<i64>> {
        Ok(*self.last_issued.lock().expect("lock"))
    }
}

#[derive(Default)]
struct FakeUserRepository {
    users: Mutex<Vec<User>>,
}

impl FakeUserRepository {
    fn with(user: User) -> Self {
        Self {
            users: Mutex::new(vec![user]),
        }
    }

    fn stored(&self, id: Uuid) -> Option<User> {
        self.users
            .lock()
            .expect("lock")
            .iter()
            .find(|user| user.id == id)
            .cloned()
    }
}

impl UserRepository for FakeUserRepository {
    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<User>> {
        Ok(self.stored(id))
    }
    async fn find_by_email(&self, _email: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }
    async fn exists_by_email(&self, _email: &str) -> laravel::Result<bool> {
        Ok(false)
    }
    async fn save(&self, user: &User, _create: bool) -> laravel::Result<User> {
        let mut users = self.users.lock().expect("lock");
        if let Some(existing) = users.iter_mut().find(|stored| stored.id == user.id) {
            *existing = user.clone();
        } else {
            users.push(user.clone());
        }
        Ok(user.clone())
    }
    async fn delete(&self, _id: Uuid) -> laravel::Result<()> {
        Ok(())
    }
    async fn has_associated_records(&self, _id: Uuid) -> laravel::Result<bool> {
        Ok(false)
    }
    async fn find_ids_with_associated_records(&self, _ids: &[Uuid]) -> laravel::Result<Vec<Uuid>> {
        Ok(vec![])
    }
    async fn find_all_with_filters(
        &self,
        _search: Option<&str>,
        _role_id: Option<Uuid>,
        _active: Option<bool>,
        _exclude_id: Option<Uuid>,
        _page: i64,
        _size: i64,
        _order_by: &str,
        _order_dir: &str,
    ) -> laravel::Result<(Vec<User>, i64)> {
        Ok((vec![], 0))
    }
    async fn update_photo(&self, _id: Uuid, _photo_path: Option<&str>) -> laravel::Result<()> {
        Ok(())
    }
}

fn user(email_verified: bool) -> User {
    User {
        id: Uuid::new_v4(),
        email: "user@example.com".into(),
        user_name: "user".into(),
        password_hash: "hash".into(),
        role: "OPERATOR".into(),
        active: true,
        email_verified,
        first_name: "John".into(),
        last_name: "Doe".into(),
        address: None,
        phone: None,
        role_id: Uuid::new_v4(),
        department_id: Some(Uuid::new_v4()),
        role_name: None,
        department_name: None,
        created_at: "2026-01-01T08:00:00".into(),
        updated_at: "2026-01-01T08:00:00".into(),
        photo_path: None,
    }
}

#[tokio::test]
async fn request_verification_issues_token_only_when_unverified() {
    let store = FakeVerificationStore::default();
    let verified = user(true);
    request_verification(&store, &verified, Some("en"))
        .await
        .expect("skipped");
    assert!(store.tokens.lock().expect("lock").is_empty());

    let pending = user(false);
    request_verification(&store, &pending, Some("en"))
        .await
        .expect("issued");
    let tokens = store.tokens.lock().expect("lock");
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].user_id, pending.id);
    assert_eq!(tokens[0].token_hash.len(), 64);
    assert!(!tokens[0].used);
    assert!(!tokens[0].expired);
}

#[tokio::test]
async fn confirm_rejects_missing_and_unknown_tokens() {
    let store = FakeVerificationStore::default();
    let repository = FakeUserRepository::default();

    let error = confirm(&store, &repository, None).await.expect_err("missing");
    assert!(matches!(error, EmailVerificationError::InvalidToken(_)));

    let error = confirm(&store, &repository, Some("  ")).await.expect_err("blank");
    assert!(matches!(error, EmailVerificationError::InvalidToken(_)));

    let error = confirm(&store, &repository, Some("unknown"))
        .await
        .expect_err("unknown");
    assert!(matches!(error, EmailVerificationError::InvalidToken(_)));
}

#[tokio::test]
async fn confirm_rejects_expired_and_used_tokens() {
    let pending = user(false);
    let repository = FakeUserRepository::with(pending.clone());
    let store = FakeVerificationStore::default();
    let raw = "expired-token";
    store.push(VerificationToken {
        id: Uuid::new_v4(),
        user_id: pending.id,
        token_hash: verification_tokens::hash(raw),
        expired: true,
        used: false,
    });

    let error = confirm(&store, &repository, Some(raw)).await.expect_err("expired");
    assert!(matches!(error, EmailVerificationError::ExpiredToken(_)));

    let raw_used = "used-token";
    store.push(VerificationToken {
        id: Uuid::new_v4(),
        user_id: pending.id,
        token_hash: verification_tokens::hash(raw_used),
        expired: false,
        used: true,
    });
    let error = confirm(&store, &repository, Some(raw_used)).await.expect_err("used");
    assert!(matches!(error, EmailVerificationError::UsedToken(_)));
}

#[tokio::test]
async fn confirm_marks_token_used_and_user_verified() {
    let pending = user(false);
    let repository = FakeUserRepository::with(pending.clone());
    let store = FakeVerificationStore::default();
    let raw = "valid-token";
    let token_id = Uuid::new_v4();
    store.push(VerificationToken {
        id: token_id,
        user_id: pending.id,
        token_hash: verification_tokens::hash(raw),
        expired: false,
        used: false,
    });

    confirm(&store, &repository, Some(raw)).await.expect("confirmed");

    assert!(repository.stored(pending.id).expect("user").email_verified);
    assert!(store.find(&verification_tokens::hash(raw)).expect("token").used);

    confirm(&store, &repository, Some(raw))
        .await
        .expect("already verified user returns ok");
}

#[tokio::test]
async fn resend_validates_user_verified_and_cooldown() {
    let store = FakeVerificationStore::default();
    let repository = FakeUserRepository::default();
    let error = resend(&store, &repository, Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, EmailVerificationError::NotFound(_)));

    let verified = user(true);
    let repository = FakeUserRepository::with(verified.clone());
    resend(&store, &repository, verified.id).await.expect("skipped");
    assert!(store.tokens.lock().expect("lock").is_empty());

    let pending = user(false);
    let repository = FakeUserRepository::with(pending.clone());
    *store.last_issued.lock().expect("lock") = Some(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_secs() as i64,
    );
    let error = resend(&store, &repository, pending.id).await.expect_err("rate limited");
    assert!(matches!(error, EmailVerificationError::RateLimited(_)));
}
