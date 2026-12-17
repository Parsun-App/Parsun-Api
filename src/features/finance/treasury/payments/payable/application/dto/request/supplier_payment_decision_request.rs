#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct SupplierPaymentDecisionRequest {
    pub reason: Option<String>,
}
