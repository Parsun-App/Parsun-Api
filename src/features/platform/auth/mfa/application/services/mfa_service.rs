use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::features::platform::auth::authentication::application::dto::response::authenticated_entity_response::AuthenticatedEntityResponse;
use crate::features::platform::auth::authentication::application::dto::response::authentication_response::AuthenticationResponse;
use crate::features::platform::auth::mfa::application::exceptions::MfaError;
use crate::features::platform::auth::mfa::application::ports::out::mfa_store::MfaStore;
use crate::features::platform::auth::mfa::domain::entity::mfa_account::MfaAccount;
use crate::features::platform::auth::user::verification::domain::services::verification_tokens;
use crate::shared::infrastructure::security::issue_access_token;
use laravel::db;

const SETUP_SECONDS: i64 = 600;
const CHALLENGE_SECONDS: i64 = 300;
const RECOVERY_CODE_COUNT: usize = 10;
const RECOVERY_CODE_LENGTH: usize = 22;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MfaStatus {
    pub enabled: bool,
    pub recovery_codes_remaining: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MfaSetup {
    pub secret: String,
    pub otpauth_uri: String,
    pub expires_in: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryCodes {
    pub recovery_codes: Vec<String>,
}

fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

async fn load_user_credentials(user_id: Uuid) -> Result<(String, String, bool), MfaError> {
    #[derive(Debug, db::FromRow)]
    struct CredentialsRow {
        password_hash: String,
        email: String,
        active: bool,
    }
    let row: Option<CredentialsRow> = db::query!("SELECT password_hash, email, active FROM users WHERE id = {user_id}")
        .select_one_as()
        .await?;
    let row = row.ok_or_else(|| MfaError::InvalidCredentials("Invalid credentials".into()))?;
    Ok((row.password_hash, row.email, row.active))
}

async fn reauthenticate(user_id: Uuid, password: &str) -> Result<(String, String), MfaError> {
    let (hash, email, active) = load_user_credentials(user_id).await?;
    if !active || !laravel::hash::check(password, &hash).await {
        return Err(MfaError::InvalidCredentials(
            "Invalid MFA code or current password".into(),
        ));
    }
    Ok((hash, email))
}

fn validate_not_blank(value: &str, message: &str) -> Result<(), MfaError> {
    if value.trim().is_empty() {
        return Err(MfaError::Validation(message.into()));
    }
    Ok(())
}

pub async fn status<S: MfaStore>(store: &S, user_id: Uuid) -> Result<MfaStatus, MfaError> {
    let subject_id = user_id.to_string();
    match store.find(&subject_id).await? {
        Some(account) => Ok(MfaStatus {
            enabled: account.enabled,
            recovery_codes_remaining: if account.enabled {
                account.recovery_hashes.len() as i64
            } else {
                0
            },
        }),
        None => Ok(MfaStatus {
            enabled: false,
            recovery_codes_remaining: 0,
        }),
    }
}

pub async fn setup<S: MfaStore>(store: &S, user_id: Uuid, password: &str) -> Result<MfaSetup, MfaError> {
    validate_not_blank(password, "Password is required")?;
    let subject_id = user_id.to_string();
    let mut account = store.lock(&subject_id).await?;
    let (_, email) = reauthenticate(user_id, password).await?;
    if account.enabled {
        return Err(MfaError::Validation("MFA is already enabled".into()));
    }
    let secret = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
        .to_uppercase()
        .chars()
        .take(32)
        .collect::<String>();
    account.secret = Some(secret.clone());
    account.setup_expires_at = Some(now_epoch() + SETUP_SECONDS);
    account.last_step = -1;
    store.save(&account).await?;
    let uri = format!("otpauth://totp/Parsun:{email}?secret={secret}&issuer=Parsun&algorithm=SHA1&digits=6&period=30");
    Ok(MfaSetup {
        secret,
        otpauth_uri: uri,
        expires_in: SETUP_SECONDS,
    })
}

pub async fn enable<S: MfaStore>(store: &S, user_id: Uuid, code: &str) -> Result<RecoveryCodes, MfaError> {
    validate_not_blank(code, "Code is required")?;
    let subject_id = user_id.to_string();
    let mut account = store.lock(&subject_id).await?;
    let now = now_epoch();
    let setup_valid = account.secret.is_some() && account.setup_expires_at.is_some_and(|expires| expires > now);
    if account.enabled || !setup_valid {
        return Err(MfaError::InvalidCredentials(
            "MFA setup has expired; start again".into(),
        ));
    }
    let mut recovery_codes = Vec::new();
    let mut recovery_hashes = Vec::new();
    for _ in 0..RECOVERY_CODE_COUNT {
        let code = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
            .chars()
            .take(RECOVERY_CODE_LENGTH)
            .collect::<String>();
        recovery_hashes.push(verification_tokens::hash(&code));
        recovery_codes.push(code);
    }
    account.enabled = true;
    account.setup_expires_at = None;
    account.challenge_hash = None;
    account.challenge_expires_at = None;
    account.recovery_hashes = recovery_hashes;
    account.failures = 0;
    store.save(&account).await?;
    revoke_refresh_tokens(user_id).await?;
    Ok(RecoveryCodes { recovery_codes })
}

pub async fn disable<S: MfaStore>(store: &S, user_id: Uuid, password: &str, code: &str) -> Result<(), MfaError> {
    validate_not_blank(password, "Password is required")?;
    validate_not_blank(code, "Code is required")?;
    let subject_id = user_id.to_string();
    let mut account = store.lock(&subject_id).await?;
    reauthenticate(user_id, password).await?;
    if !account.enabled {
        return Err(MfaError::InvalidCredentials(
            "Invalid MFA code or current password".into(),
        ));
    }
    account.enabled = false;
    account.secret = None;
    account.recovery_hashes.clear();
    account.last_step = -1;
    account.setup_expires_at = None;
    account.challenge_hash = None;
    account.challenge_expires_at = None;
    account.failures = 0;
    store.save(&account).await?;
    revoke_refresh_tokens(user_id).await?;
    Ok(())
}

async fn revoke_refresh_tokens(user_id: Uuid) -> Result<(), MfaError> {
    db::query!("UPDATE refresh_tokens SET revoked = true WHERE subject_id = {user_id}")
        .update()
        .await?;
    Ok(())
}

pub async fn verify<S: MfaStore>(
    store: &S,
    challenge_token: &str,
    code: &str,
) -> Result<AuthenticationResponse, MfaError> {
    validate_not_blank(challenge_token, "Challenge token is required")?;
    validate_not_blank(code, "Code is required")?;
    let hash = verification_tokens::hash(challenge_token);
    let Some(mut account) = store.lock_by_challenge(&hash).await? else {
        return Err(MfaError::InvalidCredentials("Invalid or expired MFA challenge".into()));
    };
    let now = now_epoch();
    if !account.enabled || account.challenge_expires_at.is_none_or(|expires| expires <= now) {
        return Err(MfaError::InvalidCredentials("Invalid or expired MFA challenge".into()));
    }
    let user_id = Uuid::parse_str(&account.subject_id)
        .map_err(|_| MfaError::InvalidCredentials("Invalid or expired MFA challenge".into()))?;

    #[derive(Debug, db::FromRow)]
    struct VerifyUserRow {
        id: Uuid,
        email: String,
        user_name: String,
        role: String,
        active: bool,
        created_at: String,
        updated_at: String,
        photo_path: Option<String>,
    }
    let user: Option<VerifyUserRow> = db::query!(
        "SELECT id, email, user_name, role, active,
                to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                photo_path
         FROM users WHERE id = {user_id}"
    )
    .select_one_as()
    .await?;
    let user = user.ok_or_else(|| MfaError::InvalidCredentials("Account is not active".into()))?;
    if !user.active {
        return Err(MfaError::InvalidCredentials("Account is not active".into()));
    }
    account.challenge_hash = None;
    account.challenge_expires_at = None;
    account.failures = 0;
    store.save(&account).await?;
    let (access_token, expires_in) = issue_access_token(user.id, &user.email, &user.role)
        .map_err(|error| MfaError::Infrastructure(error.to_string()))?;
    let refresh_token = Uuid::new_v4().to_string();
    let refresh_id = Uuid::new_v4();
    let subject_id = user.id;
    let token = refresh_token.clone();
    db::query!(
        "INSERT INTO refresh_tokens (id, subject_id, subject_type, token, expires_at, revoked, created_at)
         VALUES ({refresh_id}, {subject_id}, 'USER', {token}, CURRENT_TIMESTAMP + make_interval(secs => 2592000), false, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    Ok(AuthenticationResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".into(),
        expires_in,
        entity: Some(AuthenticatedEntityResponse {
            id: user.id,
            email: user.email,
            user_name: user.user_name,
            kind: "USER".into(),
            role: user.role,
            active: user.active,
            created_at: user.created_at,
            updated_at: user.updated_at,
            photo_path: user.photo_path,
        }),
        mfa_required: false,
        challenge_token: None,
    })
}

pub fn validate_input(value: Option<&str>, max: usize, message: &str) -> Result<String, MfaError> {
    let value = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| MfaError::Validation(message.into()))?;
    if value.chars().count() > max {
        return Err(MfaError::Validation(message.into()));
    }
    Ok(value.to_owned())
}
