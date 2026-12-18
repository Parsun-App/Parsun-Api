use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;
use laravel::str::Uuid;

#[derive(Debug, Clone)]
pub struct JwtUser {
    pub id: Uuid,
    pub email: String,
    pub role: String,
}

impl Authenticatable for JwtUser {
    type Id = String;
    fn auth_id(&self) -> String {
        self.id.to_string()
    }
    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }
    fn remember_token(&self) -> Option<&str> {
        None
    }
}
