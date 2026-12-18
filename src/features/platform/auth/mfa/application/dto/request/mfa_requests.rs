use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct PasswordRequest {
    pub password: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct CodeRequest {
    pub code: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct DisableRequest {
    pub password: Option<String>,
    pub code: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct VerifyRequest {
    pub challenge_token: Option<String>,
    pub code: Option<String>,
}
