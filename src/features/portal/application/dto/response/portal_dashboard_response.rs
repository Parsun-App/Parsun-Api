use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalDashboardResponse {
    pub draft_quotes: i64,
    pub confirmed_orders: i64,
    pub pending_invoices: i64,
    pub pending_amount: f64,
    pub available_balance: f64,
    pub recent_activity: Vec<RecentActivityItem>,
    pub pending_orders: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentActivityItem {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
    pub number: String,
    pub status: String,
    pub amount: f64,
    pub date: Option<String>,
}
