use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierBalanceResponse {
    pub supplier_id: Uuid,
    pub total_balance: f64,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}
