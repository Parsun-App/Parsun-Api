use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreditNoteResponse {
    pub id: Uuid,
    pub note_number: String,
    pub customer_id: Uuid,
    pub customer_name: Option<String>,
    pub customer_rif: Option<String>,
    pub invoice_id: Uuid,
    pub invoice_number: Option<String>,
    pub amount: f64,
    pub reason: String,
    pub created_by: Uuid,
    pub created_by_name: String,
    pub created_at: String,
    pub updated_at: String,
}
