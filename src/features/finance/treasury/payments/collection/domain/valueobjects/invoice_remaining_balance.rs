use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct InvoiceRemainingBalance {
    pub invoice_id: Uuid,
    pub remaining_amount: Decimal,
}

impl InvoiceRemainingBalance {
    pub fn new(invoice_id: Uuid, remaining_amount: Decimal) -> Self {
        Self {
            invoice_id,
            remaining_amount,
        }
    }
}
