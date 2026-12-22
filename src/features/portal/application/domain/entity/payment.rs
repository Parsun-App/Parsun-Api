use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Payment {
    pub id: Uuid,
    pub payment_number: String,
    pub customer_id: Uuid,
    pub amount: Decimal,
    pub balance_amount: Decimal,
    pub payment_method_id: Option<Uuid>,
    pub payment_method_name: Option<String>,
    pub source: String,
    pub reference_number: Option<String>,
    pub payment_date: String,
    pub notes: Option<String>,
    pub status: String,
    pub applied_amount: Decimal,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub cancelled_reason: Option<String>,
    pub verified_by: Option<Uuid>,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<String>,
    pub target_invoice_id: Option<Uuid>,
    pub target_order_id: Option<Uuid>,
    pub is_advance: bool,
    pub voucher_path: Option<String>,
}

impl Payment {
    pub fn voucher_url(&self) -> Option<String> {
        self.voucher_path.as_ref().map(|path| format!("/api/files/{path}"))
    }
}
