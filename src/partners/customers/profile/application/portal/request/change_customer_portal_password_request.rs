#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ChangeCustomerPortalPasswordRequest {
    pub new_password: Option<String>,
}
