use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateInvoiceRequest {
    pub customer_id: Option<Uuid>,
}
