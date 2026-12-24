#[derive(Debug, Clone)]
pub struct BalanceMovementReportResponse {
    pub customer_name: String,
    pub kind: String,
    pub amount: f64,
    pub number: Option<String>,
    pub reference_number: Option<String>,
    pub created_at: Option<String>,
}
