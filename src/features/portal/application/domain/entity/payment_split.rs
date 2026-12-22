use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct PaymentSplit {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub payment_method_id: Option<Uuid>,
    pub payment_method_name: Option<String>,
    pub source: String,
    pub amount: Decimal,
    pub reference_number: Option<String>,
    pub voucher_path: Option<String>,
}

impl PaymentSplit {
    pub fn voucher_url(&self) -> Option<String> {
        self.voucher_path.as_ref().map(|path| format!("/api/files/{path}"))
    }
}
