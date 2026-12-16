use serde::Serialize;

use super::AuthenticatedEntityResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub entity: Option<AuthenticatedEntityResponse>,
    pub mfa_required: bool,
    pub challenge_token: Option<String>,
}
