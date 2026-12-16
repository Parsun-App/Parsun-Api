use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct MonthlySalesResponse {
    pub month: String,
    pub total: f64,
}
