use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalQuoteSummaryResponse {
    pub pending_count: i64,
    pub total_amount: f64,
}
