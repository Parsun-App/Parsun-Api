#[laravel::input]
#[validate(anyone)]
pub struct VerifyPasswordRequest {
    pub password: Option<String>,
}
