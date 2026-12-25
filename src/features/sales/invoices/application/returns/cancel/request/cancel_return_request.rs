#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CancelReturnRequest {
    pub reason: Option<String>,
    pub confirmation_password: Option<String>,
}
