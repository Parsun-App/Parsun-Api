use laravel::db;
use laravel::str::Uuid;
use serde::Serialize;

use crate::features::platform::auth::authentication::application::dto::response::{
    Address, AuthenticatedEntityResponse, AuthenticationResponse, UserResponse,
};
use crate::features::platform::auth::authentication::application::login::request::{LoginRequest, RefreshTokenRequest};
use crate::shared::infrastructure::security::{auth_settings, issue_access_token};

#[derive(Debug, db::FromRow)]
struct LoginRow {
    id: Uuid,
    email: String,
    user_name: String,
    password_hash: String,
    role: String,
    active: bool,
    email_verified: bool,
    created_at: String,
    updated_at: String,
    first_name: String,
    last_name: String,
    phone: Option<String>,
    photo_path: Option<String>,
    role_id: Uuid,
    department_id: Option<Uuid>,
}

#[derive(Debug, db::FromRow)]
struct ProfileRow {
    id: Uuid,
    email: String,
    user_name: String,
    role: String,
    active: bool,
    email_verified: bool,
    first_name: String,
    last_name: String,
    #[db(json)]
    address: Option<Address>,
    phone: Option<String>,
    role_id: Uuid,
    department_id: Option<Uuid>,
    role_name: Option<String>,
    department_name: Option<String>,
    created_at: String,
    updated_at: String,
    photo_path: Option<String>,
    language: String,
}

#[derive(Debug, db::FromRow)]
struct RefreshTokenRow {
    id: Uuid,
    subject_id: Uuid,
    email: String,
    user_name: String,
    role: String,
    active: bool,
    created_at: String,
    updated_at: String,
    photo_path: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorBody {
    pub message: String,
}

#[derive(Debug, thiserror::Error, laravel::errors::Status)]
pub enum AuthError {
    #[error("Invalid email or password")]
    #[status(401)]
    InvalidCredentials,
    #[error("Account is not active")]
    #[status(401)]
    InactiveAccount,
    #[error("Email is required")]
    #[status(400)]
    EmailRequired,
    #[error("Password is required")]
    #[status(400)]
    PasswordRequired,
    #[error("Contraseña incorrecta")]
    #[status(400)]
    InvalidPassword,
    #[error("Invalid refresh token")]
    #[status(401)]
    InvalidRefreshToken,
    #[error("User not found")]
    #[status(404)]
    UserNotFound,
    #[error("Infrastructure error: {0}")]
    #[status(500)]
    Infrastructure(String),
}

impl From<laravel::Error> for AuthError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl AuthError {
    pub fn status_code(&self) -> u16 {
        match self {
            AuthError::EmailRequired
            | AuthError::PasswordRequired
            | AuthError::InvalidPassword => 400,
            AuthError::UserNotFound => 404,
            AuthError::InvalidCredentials | AuthError::InactiveAccount | AuthError::InvalidRefreshToken => 401,
            AuthError::Infrastructure(_) => 500,
        }
    }
}

fn validate_login(request: &LoginRequest) -> Result<(String, String), AuthError> {
    let email = request
        .email
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(AuthError::EmailRequired)?;
    let password = request
        .password
        .as_deref()
        .filter(|value| !value.is_empty())
        .ok_or(AuthError::PasswordRequired)?;
    Ok((email.to_ascii_lowercase(), password.to_owned()))
}

fn build_auth_response(
    id: Uuid,
    email: &str,
    user_name: &str,
    role: &str,
    active: bool,
    created_at: &str,
    updated_at: &str,
    photo_path: Option<String>,
    refresh_token: String,
) -> Result<AuthenticationResponse, AuthError> {
    let (access_token, expires_in) = issue_access_token(id, email, role)?;
    Ok(AuthenticationResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_owned(),
        expires_in,
        entity: Some(AuthenticatedEntityResponse {
            id,
            email: email.to_owned(),
            user_name: user_name.to_owned(),
            kind: "USER".to_owned(),
            role: role.to_owned(),
            active,
            created_at: created_at.to_owned(),
            updated_at: updated_at.to_owned(),
            photo_path,
        }),
        mfa_required: false,
        challenge_token: None,
    })
}

async fn store_refresh_token(subject_id: Uuid, token: &str) -> Result<(), AuthError> {
    let settings = auth_settings();
    let id = laravel::str::uuid();
    let expires_secs = (settings.refresh_token_expiration / 1000) as i32;
    db::query!(
        "INSERT INTO refresh_tokens (id, subject_id, subject_type, token, expires_at, revoked, created_at)
         VALUES ({id}, {subject_id}, 'USER', {token}, CURRENT_TIMESTAMP + make_interval(secs => {expires_secs}), false, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn login(body: LoginRequest) -> Result<AuthenticationResponse, AuthError> {
    let (email, password) = validate_login(&body)?;
    let user: Option<LoginRow> = db::query!(
        "SELECT id, email, user_name, password_hash, role, active, email_verified,
                to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                first_name, last_name, phone, photo_path, role_id, department_id
         FROM users
         WHERE lower(email) = lower({email})"
    )
    .select_one_as()
    .await?;
    let Some(user) = user else {
        return Err(AuthError::InvalidCredentials);
    };
    if !user.active {
        return Err(AuthError::InactiveAccount);
    }
    if !laravel::hash::check(&password, &user.password_hash).await {
        return Err(AuthError::InvalidCredentials);
    }
    let refresh_token = laravel::str::uuid().to_string();
    store_refresh_token(user.id, &refresh_token).await?;
    build_auth_response(
        user.id,
        &user.email,
        &user.user_name,
        &user.role,
        user.active,
        &user.created_at,
        &user.updated_at,
        user.photo_path,
        refresh_token,
    )
}

pub async fn refresh(body: RefreshTokenRequest) -> Result<AuthenticationResponse, AuthError> {
    let token = body
        .refresh_token
        .filter(|value| !value.is_empty())
        .ok_or(AuthError::InvalidRefreshToken)?;
    let row: Option<RefreshTokenRow> = db::query!(
        "SELECT rt.id, rt.subject_id, u.email, u.user_name, u.role, u.active,
                to_char(u.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(u.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                u.photo_path
         FROM refresh_tokens rt
         JOIN users u ON u.id = rt.subject_id
         WHERE rt.token = {token} AND rt.revoked = false AND rt.expires_at > CURRENT_TIMESTAMP"
    )
    .select_one_as()
    .await?;
    let Some(row) = row else {
        return Err(AuthError::InvalidRefreshToken);
    };
    if !row.active {
        return Err(AuthError::InactiveAccount);
    }
    let row_id = row.id;
    db::query!("UPDATE refresh_tokens SET revoked = true WHERE id = {row_id}")
        .update()
        .await?;
    let new_refresh_token = laravel::str::uuid().to_string();
    store_refresh_token(row.subject_id, &new_refresh_token).await?;
    build_auth_response(
        row.subject_id,
        &row.email,
        &row.user_name,
        &row.role,
        row.active,
        &row.created_at,
        &row.updated_at,
        row.photo_path,
        new_refresh_token,
    )
}

pub async fn logout(body: RefreshTokenRequest) -> Result<(), AuthError> {
    if let Some(token) = body.refresh_token.filter(|value| !value.is_empty()) {
        db::query!("UPDATE refresh_tokens SET revoked = true WHERE token = {token}")
            .update()
            .await?;
    }
    Ok(())
}

pub async fn verify_password(id: Uuid, password: &str) -> Result<(), AuthError> {
    let password = password.trim();
    if password.is_empty() {
        return Err(AuthError::PasswordRequired);
    }
    #[derive(Debug, db::FromRow)]
    struct PasswordRow {
        password_hash: String,
    }
    let row: Option<PasswordRow> =
        db::query!("SELECT password_hash FROM users WHERE id = {id}")
            .select_one_as()
            .await?;
    let Some(row) = row else {
        return Err(AuthError::UserNotFound);
    };
    if !laravel::hash::check(password, &row.password_hash).await {
        return Err(AuthError::InvalidPassword);
    }
    Ok(())
}

pub async fn profile(id: Uuid) -> Result<UserResponse, AuthError> {
    let row: Option<ProfileRow> = db::query!(
        "SELECT u.id, u.email, u.user_name, u.role, u.active, u.email_verified,
                u.first_name, u.last_name, u.address, u.phone, u.role_id, u.department_id,
                r.name AS role_name, d.name AS department_name,
                to_char(u.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(u.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                u.photo_path,
                COALESCE(p.language, 'es') AS language
         FROM users u
         LEFT JOIN auth_roles r ON r.id = u.role_id
         LEFT JOIN auth_departments d ON d.id = u.department_id
         LEFT JOIN auth_user_preferences p ON p.user_id = u.id
         WHERE u.id = {id}"
    )
    .select_one_as()
    .await?;
    let Some(row) = row else {
        return Err(AuthError::UserNotFound);
    };
    Ok(UserResponse {
        id: row.id,
        email: row.email,
        user_name: row.user_name,
        role: row.role,
        active: row.active,
        email_verified: row.email_verified,
        deletable: true,
        first_name: Some(row.first_name),
        last_name: Some(row.last_name),
        address: row.address,
        phone: row.phone,
        role_id: row.role_id,
        department_id: row.department_id,
        role_name: row.role_name,
        department_name: row.department_name,
        created_at: row.created_at,
        updated_at: row.updated_at,
        photo_path: row.photo_path,
        language: row.language,
    })
}
