#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmPurchaseRequest {
    pub confirmation_password: Option<String>,
}
