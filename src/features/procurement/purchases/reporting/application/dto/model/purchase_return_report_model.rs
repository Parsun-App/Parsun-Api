#[derive(Debug, Clone)]
pub struct PurchaseReturnDocumentData {
    pub header: PurchaseReturnDocumentHeader,
    pub lines: Vec<PurchaseReturnDocumentLine>,
}

#[derive(Debug, Clone)]
pub struct PurchaseReturnDocumentHeader {
    pub return_number: String,
    pub purchase_number: String,
    pub supplier_name: String,
    pub supplier_rif: String,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub created_by_name: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct PurchaseReturnDocumentLine {
    pub product_code: String,
    pub product_name: String,
    pub quantity: f64,
    pub unit_cost: f64,
    pub subtotal: f64,
    pub warehouses: String,
}

#[derive(Debug, Clone)]
pub struct PurchaseReturnListRow {
    pub return_number: String,
    pub purchase_number: String,
    pub supplier_name: String,
    pub return_type: String,
    pub total: f64,
    pub created_at: String,
}
