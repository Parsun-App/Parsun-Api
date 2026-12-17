use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, laravel::db::FromRow)]
pub struct PaymentAllocationEntity {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub invoice_id: Uuid,
    pub allocated_amount: Decimal,
    pub created_at: String,
}
