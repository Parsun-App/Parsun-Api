use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ProfitSummaryResponse {
    pub billing: f64,
    pub expenses: f64,
    pub net: f64,
}
