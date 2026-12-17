use std::sync::Mutex;

use app::features::platform::auth::mfa::application::exceptions::MfaError;
use app::features::platform::auth::mfa::application::ports::out::mfa_store::MfaStore;
use app::features::platform::auth::mfa::application::services::mfa_service::{disable, enable, setup, status, verify};
use app::features::platform::auth::mfa::domain::entity::mfa_account::MfaAccount;
use app::features::platform::auth::user::verification::domain::services::verification_tokens;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_id;

const ADMIN_PASSWORD: &str = "49510561Gabriel.";

#[derive(Default)]
struct FakeMfaStore {
    accounts: Mutex<Vec<MfaAccount>>,
}

impl FakeMfaStore {
    fn with(account: MfaAccount) -> Self {
        Self {
            accounts: Mutex::new(vec![account]),
        }
    }

    fn find_sync(&self, subject_id: &str) -> Option<MfaAccount> {
        self.accounts
            .lock()
            .expect("lock")
            .iter()
            .find(|account| account.subject_id == subject_id)
            .cloned()
    }
}

impl MfaStore for FakeMfaStore {
    async fn find(&self, subject_id: &str) -> laravel::Result<Option<MfaAccount>> {
        Ok(self.find_sync(subject_id))
    }

    async fn lock(&self, subject_id: &str) -> laravel::Result<MfaAccount> {
        let mut accounts = self.accounts.lock().expect("lock");
        if let Some(existing) = accounts.iter().find(|account| account.subject_id == subject_id) {
            return Ok(existing.clone());
        }
        let account = MfaAccount::new(subject_id.to_owned());
        accounts.push(account.clone());
        Ok(account)
    }

    async fn lock_by_challenge(&self, challenge_hash: &str) -> laravel::Result<Option<MfaAccount>> {
        Ok(self
            .accounts
            .lock()
            .expect("lock")
            .iter()
            .find(|account| account.challenge_hash.as_deref() == Some(challenge_hash))
            .cloned())
    }

    async fn save(&self, account: &MfaAccount) -> laravel::Result<()> {
        let mut accounts = self.accounts.lock().expect("lock");
        if let Some(existing) = accounts
            .iter_mut()
            .find(|stored| stored.subject_id == account.subject_id)
        {
            *existing = account.clone();
        } else {
            accounts.push(account.clone());
        }
        Ok(())
    }
}

#[tokio::test]
async fn status_defaults_to_disabled_without_account() {
    let store = FakeMfaStore::default();
    let status = status(&store, admin_id()).await.expect("status");

    assert!(!status.enabled);
    assert_eq!(status.recovery_codes_remaining, 0);
}

#[tokio::test]
async fn status_reports_enabled_and_remaining_recovery_codes() {
    let mut account = MfaAccount::new(admin_id().to_string());
    account.enabled = true;
    account.recovery_hashes = vec!["a".into(), "b".into()];
    let store = FakeMfaStore::with(account);

    let status = status(&store, admin_id()).await.expect("status");
    assert!(status.enabled);
    assert_eq!(status.recovery_codes_remaining, 2);
}

#[laravel::test]
async fn setup_creates_secret_for_non_enabled_account(_app: Application) {
    let store = FakeMfaStore::default();
    let result = setup(&store, admin_id(), ADMIN_PASSWORD).await.expect("setup");

    assert_eq!(result.secret.len(), 32);
    assert_eq!(result.expires_in, 600);
    assert!(
        result
            .otpauth_uri
            .starts_with("otpauth://totp/Parsun:gabriel@gmail.com?secret=")
    );
    assert!(result.otpauth_uri.contains("issuer=Parsun"));

    let account = store.find_sync(&admin_id().to_string()).expect("account");
    assert!(!account.enabled);
    assert_eq!(account.secret.as_deref(), Some(result.secret.as_str()));
    assert!(account.setup_expires_at.is_some());
    assert_eq!(account.last_step, -1);
}

#[laravel::test]
async fn setup_validates_password_and_rejects_already_enabled(_app: Application) {
    let store = FakeMfaStore::default();
    let error = setup(&store, admin_id(), "   ").await.expect_err("blank");
    assert!(matches!(error, MfaError::Validation(_)));

    let error = setup(&store, admin_id(), "wrong-password").await.expect_err("wrong");
    assert!(matches!(error, MfaError::InvalidCredentials(_)));

    let mut enabled = MfaAccount::new(admin_id().to_string());
    enabled.enabled = true;
    let enabled_store = FakeMfaStore::with(enabled);
    let error = setup(&enabled_store, admin_id(), ADMIN_PASSWORD)
        .await
        .expect_err("enabled");
    assert!(matches!(error, MfaError::Validation(_)));
}

#[laravel::test]
async fn enable_generates_recovery_codes_and_enables_account(_app: Application) {
    let mut account = MfaAccount::new(admin_id().to_string());
    account.secret = Some("SECRET".into());
    account.setup_expires_at = Some(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_secs() as i64
            + 600,
    );
    let store = FakeMfaStore::with(account);

    let result = enable(&store, admin_id(), "123456").await.expect("enabled");
    assert_eq!(result.recovery_codes.len(), 10);
    assert!(result.recovery_codes.iter().all(|code| code.len() == 22));

    let stored = store.find_sync(&admin_id().to_string()).expect("account");
    assert!(stored.enabled);
    assert_eq!(stored.recovery_hashes.len(), 10);
    assert!(stored.setup_expires_at.is_none());
    assert!(stored.challenge_hash.is_none());

    let error = enable(&store, admin_id(), "123456").await.expect_err("already enabled");
    assert!(matches!(error, MfaError::InvalidCredentials(_)));
}

#[laravel::test]
async fn enable_rejects_missing_code_and_expired_or_missing_setup(_app: Application) {
    let store = FakeMfaStore::default();
    let error = enable(&store, admin_id(), "  ").await.expect_err("blank code");
    assert!(matches!(error, MfaError::Validation(_)));

    let mut expired = MfaAccount::new(admin_id().to_string());
    expired.secret = Some("SECRET".into());
    expired.setup_expires_at = Some(1);
    let expired_store = FakeMfaStore::with(expired);
    let error = enable(&expired_store, admin_id(), "123456").await.expect_err("expired");
    assert!(matches!(error, MfaError::InvalidCredentials(_)));

    let error = enable(&FakeMfaStore::default(), admin_id(), "123456")
        .await
        .expect_err("no setup");
    assert!(matches!(error, MfaError::InvalidCredentials(_)));
}

#[laravel::test]
async fn disable_requires_enabled_account_and_valid_reauthentication(_app: Application) {
    let store = FakeMfaStore::default();
    let error = disable(&store, admin_id(), ADMIN_PASSWORD, "123456")
        .await
        .expect_err("not enabled");
    assert!(matches!(error, MfaError::InvalidCredentials(_)));

    let mut enabled = MfaAccount::new(admin_id().to_string());
    enabled.enabled = true;
    enabled.secret = Some("SECRET".into());
    enabled.recovery_hashes = vec!["hash".into()];
    let store = FakeMfaStore::with(enabled);

    let error = disable(&store, admin_id(), "wrong", "123456")
        .await
        .expect_err("wrong password");
    assert!(matches!(error, MfaError::InvalidCredentials(_)));

    disable(&store, admin_id(), ADMIN_PASSWORD, "123456")
        .await
        .expect("disabled");
    let stored = store.find_sync(&admin_id().to_string()).expect("account");
    assert!(!stored.enabled);
    assert!(stored.secret.is_none());
    assert!(stored.recovery_hashes.is_empty());
    assert_eq!(stored.last_step, -1);
}

#[laravel::test]
async fn verify_rejects_invalid_challenges_and_missing_fields(_app: Application) {
    let store = FakeMfaStore::default();
    let error = verify(&store, "  ", "123456").await.expect_err("blank challenge");
    assert!(matches!(error, MfaError::Validation(_)));
    let error = verify(&store, "challenge", " ").await.expect_err("blank code");
    assert!(matches!(error, MfaError::Validation(_)));
    let error = verify(&store, "challenge", "123456")
        .await
        .expect_err("unknown challenge");
    assert!(matches!(error, MfaError::InvalidCredentials(_)));

    let mut account = MfaAccount::new(admin_id().to_string());
    account.enabled = true;
    account.challenge_hash = Some(verification_tokens::hash("challenge"));
    account.challenge_expires_at = Some(1);
    let store = FakeMfaStore::with(account);
    let error = verify(&store, "challenge", "123456")
        .await
        .expect_err("expired challenge");
    assert!(matches!(error, MfaError::InvalidCredentials(_)));
}

#[laravel::test]
async fn verify_completes_challenge_and_issues_tokens(_app: Application) {
    let challenge = format!("challenge-{}", Uuid::new_v4());
    let mut account = MfaAccount::new(admin_id().to_string());
    account.enabled = true;
    account.challenge_hash = Some(verification_tokens::hash(&challenge));
    account.challenge_expires_at = Some(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_secs() as i64
            + 300,
    );
    let store = FakeMfaStore::with(account);

    let response = verify(&store, &challenge, "123456").await.expect("verified");
    assert_eq!(response.token_type, "Bearer");
    assert!(!response.access_token.is_empty());
    assert!(!response.refresh_token.is_empty());
    assert!(!response.mfa_required);
    let entity = response.entity.expect("entity");
    assert_eq!(entity.email, "gabriel@gmail.com");
    assert_eq!(entity.role, "SUPER_ADMIN");

    let stored = store.find_sync(&admin_id().to_string()).expect("account");
    assert!(stored.challenge_hash.is_none());
    assert!(stored.challenge_expires_at.is_none());
    assert_eq!(stored.failures, 0);
}
