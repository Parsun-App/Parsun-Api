#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CancelInvoiceRequest {
    pub reason: Option<String>,
}
