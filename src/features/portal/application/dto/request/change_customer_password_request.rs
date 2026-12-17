#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ChangeCustomerPasswordRequest {
    pub current_password: Option<String>,
    pub new_password: Option<String>,
}
