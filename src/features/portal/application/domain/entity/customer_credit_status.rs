use laravel::numeric::Decimal;

#[derive(Debug, Clone, Default)]
pub struct CustomerCreditStatus {
    pub credit_limit: Decimal,
    pub balance_in_favor: Decimal,
    pub current_debt: Decimal,
    pub pending_orders_amount: Decimal,
    pub available_credit: Decimal,
}
