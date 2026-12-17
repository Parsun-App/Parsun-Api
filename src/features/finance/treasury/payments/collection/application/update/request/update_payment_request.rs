use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePaymentRequest {
    pub reference_number: Option<String>,
    pub payment_date: Option<String>,
    pub payment_method_id: Option<Uuid>,
    pub notes: Option<String>,
}
