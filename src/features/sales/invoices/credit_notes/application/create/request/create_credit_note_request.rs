use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateCreditNoteRequest {
    pub customer_id: Option<Uuid>,
    pub invoice_id: Option<Uuid>,
    pub amount: Option<f64>,
    pub reason: Option<String>,
}
