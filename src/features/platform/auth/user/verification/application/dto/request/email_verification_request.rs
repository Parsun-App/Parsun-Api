use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct ConfirmRequest {
    pub token: Option<String>,
}
