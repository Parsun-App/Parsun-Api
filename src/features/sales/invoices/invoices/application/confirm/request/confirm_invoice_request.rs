use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmInvoiceRequest {
    pub confirmation_password: Option<String>,
    pub use_balance: Option<bool>,
    pub balance_amount: Option<f64>,
    pub payment_method_id: Option<Uuid>,
}
