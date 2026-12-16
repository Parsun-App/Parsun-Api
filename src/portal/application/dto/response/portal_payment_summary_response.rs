use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalPaymentSummaryResponse {
    pub applied_total: f64,
    pub pending_total: f64,
    pub total_payments: i64,
}
