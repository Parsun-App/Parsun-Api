use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PayablesSummaryResponse {
    pub total_debt: f64,
    pub total_suppliers_with_debt: i64,
    pub total_purchases_with_debt: i64,
    pub calculated_at: String,
}
