#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct RejectPaymentRequest {
    pub reason: Option<String>,
}
