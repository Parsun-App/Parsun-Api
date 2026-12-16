use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AccountsReceivableRow {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub rif: String,
    pub credit_limit: Decimal,
    pub pending_balance: Decimal,
    pub available_credit: Decimal,
    pub age0_30: Decimal,
    pub age31_60: Decimal,
    pub age61_90: Decimal,
    pub age91_120: Decimal,
    pub age120_plus: Decimal,
}
