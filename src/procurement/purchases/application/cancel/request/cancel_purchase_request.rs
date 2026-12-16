#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CancelPurchaseRequest {
    pub reason: Option<String>,
}
