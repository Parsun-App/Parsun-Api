#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseReturnRow {
    pub id: uuid::Uuid,
    pub return_number: String,
    pub purchase_id: uuid::Uuid,
    pub supplier_id: uuid::Uuid,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub created_by: uuid::Uuid,
    pub created_by_name: String,
    pub status: String,
    pub cancelled_reason: Option<String>,
    pub cancelled_at: Option<String>,
    pub cancelled_by: Option<uuid::Uuid>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseReturnListRow {
    pub id: uuid::Uuid,
    pub return_number: String,
    pub purchase_id: uuid::Uuid,
    pub supplier_id: uuid::Uuid,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub created_by: uuid::Uuid,
    pub created_by_name: String,
    pub created_at: String,
    pub updated_at: String,
    pub line_count: i64,
    pub status: String,
}

impl From<PurchaseReturnListRow> for PurchaseReturnRow {
    fn from(row: PurchaseReturnListRow) -> Self {
        Self {
            id: row.id,
            return_number: row.return_number,
            purchase_id: row.purchase_id,
            supplier_id: row.supplier_id,
            return_type: row.return_type,
            reason: row.reason,
            total: row.total,
            created_by: row.created_by,
            created_by_name: row.created_by_name,
            created_at: row.created_at,
            updated_at: row.updated_at,
            status: row.status,
            cancelled_reason: None,
            cancelled_at: None,
            cancelled_by: None,
        }
    }
}
