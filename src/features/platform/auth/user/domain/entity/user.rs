use uuid::Uuid;

use crate::features::platform::auth::user::domain::valueobjects::user_profile::Address;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub user_name: String,
    pub password_hash: String,
    pub role: String,
    pub active: bool,
    pub email_verified: bool,
    pub first_name: String,
    pub last_name: String,
    pub address: Option<Address>,
    pub phone: Option<String>,
    pub role_id: Uuid,
    pub department_id: Option<Uuid>,
    pub role_name: Option<String>,
    pub department_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub photo_path: Option<String>,
}

impl User {
    pub fn can_authenticate(&self) -> bool {
        self.active
    }
}
