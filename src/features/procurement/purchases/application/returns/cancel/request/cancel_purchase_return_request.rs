#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CancelPurchaseReturnRequest {
    pub reason: Option<String>,
    pub confirmation_password: Option<String>,
}
