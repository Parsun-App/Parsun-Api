use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::domain::entity::user::User;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::features::platform::auth::user::verification::application::exceptions::EmailVerificationError;
use crate::features::platform::auth::user::verification::application::ports::out::email_verification_store::EmailVerificationStore;
use crate::features::platform::auth::user::verification::domain::entity::verification_token::VerificationToken;
use crate::features::platform::auth::user::verification::domain::services::verification_tokens;

const TTL_SECONDS: i64 = 86_400;
const COOLDOWN_SECONDS: i64 = 60;

fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn normalize_language(language: Option<&str>) -> String {
    match language {
        Some("en") => "en".into(),
        _ => "es".into(),
    }
}

async fn issue<S: EmailVerificationStore>(
    store: &S,
    user: &User,
    _language: String,
) -> Result<(), EmailVerificationError> {
    let raw = verification_tokens::generate();
    store.invalidate_active(user.id).await?;
    let token = VerificationToken {
        id: Uuid::new_v4(),
        user_id: user.id,
        token_hash: verification_tokens::hash(&raw),
        expired: false,
        used: false,
    };
    store.create(&token, TTL_SECONDS).await?;
    Ok(())
}

pub async fn request_verification<S: EmailVerificationStore>(
    store: &S,
    user: &User,
    language: Option<&str>,
) -> Result<(), EmailVerificationError> {
    if user.email_verified {
        return Ok(());
    }
    issue(store, user, normalize_language(language)).await
}

pub async fn resend<S: EmailVerificationStore, R: UserRepository>(
    store: &S,
    repository: &R,
    user_id: Uuid,
) -> Result<(), EmailVerificationError> {
    let user = repository
        .find_by_id(user_id)
        .await?
        .ok_or_else(|| EmailVerificationError::NotFound(format!("User not found with id: {user_id}")))?;
    if user.email_verified {
        return Ok(());
    }
    if let Some(last) = store.last_issued_epoch(user_id).await? {
        if last + COOLDOWN_SECONDS > now_epoch() {
            return Err(EmailVerificationError::RateLimited(
                "Wait before requesting a new verification email".into(),
            ));
        }
    }
    let language = PostgresUserPreferencesRepository::new()
        .find_by_user_id(user_id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    issue(store, &user, normalize_language(Some(&language))).await
}

pub async fn confirm<S: EmailVerificationStore, R: UserRepository>(
    store: &S,
    repository: &R,
    raw_token: Option<&str>,
) -> Result<(), EmailVerificationError> {
    let Some(raw_token) = raw_token.map(str::trim).filter(|value| !value.is_empty()) else {
        return Err(EmailVerificationError::InvalidToken(
            "Verification token is invalid".into(),
        ));
    };
    let hash = verification_tokens::hash(raw_token);
    let token = store
        .find_by_hash(&hash)
        .await?
        .ok_or_else(|| EmailVerificationError::InvalidToken("Verification token is invalid".into()))?;
    let mut user = repository
        .find_by_id(token.user_id)
        .await?
        .ok_or_else(|| EmailVerificationError::NotFound(format!("User not found with id: {}", token.user_id)))?;
    if user.email_verified {
        return Ok(());
    }
    if token.used {
        return Err(EmailVerificationError::UsedToken(
            "Verification token has already been used".into(),
        ));
    }
    if token.expired {
        return Err(EmailVerificationError::ExpiredToken(
            "Verification token has expired".into(),
        ));
    }
    if !store.mark_used(token.id).await? {
        return Err(EmailVerificationError::UsedToken(
            "Verification token has already been used".into(),
        ));
    }
    user.email_verified = true;
    repository.save(&user, false).await?;
    Ok(())
}
