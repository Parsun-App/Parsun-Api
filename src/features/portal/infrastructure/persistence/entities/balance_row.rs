use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct BalanceRow {
    pub invoice_id: Uuid,
    pub issue_date: String,
    pub remaining_amount: Decimal,
}
