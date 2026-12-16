use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, laravel::db::FromRow)]
pub struct SupplierPaymentEntity {
    pub id: Uuid,
    pub payment_number: String,
    pub supplier_id: Uuid,
    pub amount: Decimal,
    pub payment_method_id: Option<Uuid>,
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
}
