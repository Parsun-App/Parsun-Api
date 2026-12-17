use serde::Deserialize;

use crate::features::platform::auth::user::domain::valueobjects::user_profile::Address;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOwnProfileRequest {
    pub user_name: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub address: Option<Address>,
    pub phone: Option<String>,
    pub language: Option<String>,
}
