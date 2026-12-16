use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AccountReceivableRow {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub rif: String,
    pub credit_limit: Decimal,
    pub pending_balance: Decimal,
    pub available: Decimal,
    pub age0_30: Decimal,
    pub age31_60: Decimal,
    pub age61_90: Decimal,
    pub age91_120: Decimal,
    pub age120_plus: Decimal,
}

#[derive(Debug, Clone)]
pub struct AccountsReceivableSummary {
    pub total_receivable: Decimal,
    pub not_yet_due: Decimal,
    pub overdue: Decimal,
    pub customers_exceeded_credit: i32,
}
