use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalCreditStatusResponse {
    pub credit_limit: f64,
    pub balance_in_favor: f64,
    pub current_debt: f64,
    pub pending_orders_amount: f64,
    pub available_credit: f64,
}
