#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ApprovePaymentRequest {
    pub reason: Option<String>,
}
