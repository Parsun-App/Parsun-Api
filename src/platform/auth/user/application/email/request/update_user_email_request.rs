use serde::Deserialize;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserEmailRequest {
    pub email: Option<String>,
    pub current_email: Option<String>,
}
