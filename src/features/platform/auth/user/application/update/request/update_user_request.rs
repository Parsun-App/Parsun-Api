use serde::Deserialize;
use uuid::Uuid;

use crate::features::platform::auth::user::domain::valueobjects::user_profile::Address;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserRequest {
    pub user_name: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub address: Option<Address>,
    pub phone: Option<String>,
    pub role_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub active: Option<bool>,
    pub email_verified: Option<bool>,
    pub language: Option<String>,
}
