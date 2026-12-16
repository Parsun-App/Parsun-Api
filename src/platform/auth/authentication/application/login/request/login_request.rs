#[laravel::input]
#[validate(anyone)]
pub struct LoginRequest {
    pub email: Option<String>,
    pub password: Option<String>,
}
