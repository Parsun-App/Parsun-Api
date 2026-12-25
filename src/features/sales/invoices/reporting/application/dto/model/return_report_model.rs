#[derive(Debug, Clone)]
pub struct ReturnDocumentData {
    pub header: ReturnDocumentHeader,
    pub lines: Vec<ReturnDocumentLine>,
}

#[derive(Debug, Clone)]
pub struct ReturnDocumentHeader {
    pub return_number: String,
    pub invoice_number: String,
    pub customer_name: String,
    pub customer_rif: String,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub created_by_name: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct ReturnDocumentLine {
    pub product_code: String,
    pub product_name: String,
    pub quantity: f64,
    pub unit_price: f64,
    pub subtotal: f64,
    pub warehouses: String,
}

#[derive(Debug, Clone)]
pub struct ReturnListRow {
    pub return_number: String,
    pub invoice_number: String,
    pub customer_name: String,
    pub return_type: String,
    pub total: f64,
    pub created_at: String,
}
