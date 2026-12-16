use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, laravel::db::FromRow)]
pub struct SupplierBalanceTransactionEntity {
    pub id: Uuid,
    pub supplier_id: Uuid,
    #[db(rename = "type")]
    pub tx_type: String,
    pub amount: Decimal,
    pub reference_type: String,
    pub reference_id: Option<Uuid>,
    pub number: Option<String>,
    pub reference_number: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: Option<String>,
}
