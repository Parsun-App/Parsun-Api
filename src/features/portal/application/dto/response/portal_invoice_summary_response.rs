use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalInvoiceSummaryResponse {
    pub total_debt: f64,
    pub pending_count: i64,
    pub paid_this_month: f64,
    pub pending_approval_amount: f64,
    pub available_balance: f64,
}
