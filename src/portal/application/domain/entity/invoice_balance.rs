use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct InvoiceBalance {
    pub invoice_id: Uuid,
    pub issue_date: String,
    pub remaining_amount: Decimal,
}
