use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, laravel::db::FromRow)]
pub struct SupplierBalanceEntity {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub total_balance: Decimal,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}
