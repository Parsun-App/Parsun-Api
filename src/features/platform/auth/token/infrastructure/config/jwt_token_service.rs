use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::services::AuthSettings;
use crate::features::platform::auth::authentication::domain::entity::JwtUser;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub role: String,
    pub iat: usize,
    pub exp: usize,
}

pub fn auth_settings() -> AuthSettings {
    laravel::config().section::<AuthSettings>().clone()
}

pub fn issue_access_token(id: Uuid, email: &str, role: &str) -> laravel::Result<(String, i64)> {
    let settings = auth_settings();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(500, error))?
        .as_secs() as usize;
    let expires_in = settings.access_token_expiration.max(0);
    let exp = now + (expires_in as usize) / 1000;
    let claims = Claims {
        sub: id.to_string(),
        email: email.to_owned(),
        kind: "USER".to_owned(),
        role: role.to_owned(),
        iat: now,
        exp,
    };
    let key = EncodingKey::from_secret(settings.jwt_secret.as_bytes());
    let token = encode(&Header::new(Algorithm::HS256), &claims, &key)
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(500, error))?;
    Ok((token, expires_in))
}

pub fn decode_access_token(token: &str) -> laravel::Result<JwtUser> {
    let settings = auth_settings();
    let key = DecodingKey::from_secret(settings.jwt_secret.as_bytes());
    let data = decode::<Claims>(token, &key, &Validation::new(Algorithm::HS256))
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(401, error))?;
    let id = Uuid::parse_str(&data.claims.sub)
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(401, error))?;
    Ok(JwtUser {
        id,
        email: data.claims.email,
        role: data.claims.role,
    })
}
