use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierBalanceTransactionResponse {
    pub id: Uuid,
    pub supplier_id: Uuid,
    #[serde(rename = "type")]
    pub tx_type: String,
    pub amount: f64,
    pub reference_type: String,
    pub reference_id: Option<Uuid>,
    pub number: Option<String>,
    pub reference_number: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: Option<String>,
}
