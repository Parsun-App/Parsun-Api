use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct PurchaseDocumentRow {
    pub id: Uuid,
    pub purchase_number: String,
    pub supplier_name: String,
    pub status: String,
    pub subtotal: f64,
    pub created_at: String,
}
