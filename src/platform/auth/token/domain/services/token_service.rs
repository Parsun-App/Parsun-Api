use uuid::Uuid;

pub trait TokenService {
    fn generate_access_token(&self, id: Uuid, email: &str, role: &str) -> laravel::Result<(String, i64)>;
    fn validate_token(&self, token: &str) -> bool;
}
