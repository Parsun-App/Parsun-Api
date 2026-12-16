use serde::Deserialize;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserPasswordRequest {
    pub current_password: Option<String>,
    pub password: Option<String>,
}
