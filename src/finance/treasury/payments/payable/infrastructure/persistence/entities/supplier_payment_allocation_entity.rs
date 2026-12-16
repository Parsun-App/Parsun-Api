use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, laravel::db::FromRow)]
pub struct SupplierPaymentAllocationEntity {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub purchase_id: Uuid,
    pub allocated_amount: Decimal,
    pub created_at: String,
}
