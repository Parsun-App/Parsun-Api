use serde::Deserialize;
use uuid::Uuid;

use crate::features::platform::auth::user::domain::valueobjects::user_profile::{Address, UserProfile};

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct RegisterUserRequest {
    pub email: Option<String>,
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub address: Option<Address>,
    pub phone: Option<String>,
    pub role_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub language: Option<String>,
}

pub fn profile_of(
    first_name: Option<&str>,
    last_name: Option<&str>,
    address: Option<&Address>,
    phone: Option<&str>,
) -> Result<UserProfile, String> {
    let normalized_address = match address {
        Some(address) => Some(Address::validated(
            address.street.as_deref(),
            address.city.as_deref(),
            address.region.as_deref(),
            address.country.as_deref(),
            address.postal_code.as_deref(),
        )?),
        None => None,
    };
    UserProfile::validated(first_name, last_name, normalized_address, phone)
}
