use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Address {
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub country: Option<String>,
    #[serde(rename = "postalCode")]
    pub postal_code: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub user_name: String,
    pub role: String,
    pub active: bool,
    pub email_verified: bool,
    pub deletable: bool,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub address: Option<Address>,
    pub phone: Option<String>,
    pub role_id: Uuid,
    pub department_id: Option<Uuid>,
    pub role_name: Option<String>,
    pub department_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub photo_path: Option<String>,
    pub language: String,
}
