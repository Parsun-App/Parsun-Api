use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct PurchaseDocumentSnapshot {
    pub id: Uuid,
    pub purchase_number: String,
    pub supplier_name: String,
    pub supplier_rif: String,
    pub status: String,
    pub notes: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: String,
    pub subtotal: f64,
    pub lines: Vec<PurchaseDocumentLine>,
}

#[derive(Debug, Clone)]
pub struct PurchaseDocumentLine {
    pub product_code: String,
    pub product_name: String,
    pub quantity: f64,
    pub unit_cost: f64,
    pub subtotal: f64,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub base_quantity: f64,
}
