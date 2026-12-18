#[derive(Debug, Clone)]
pub struct InvoiceDocumentData {
    pub header: InvoiceDocumentHeader,
    pub lines: Vec<InvoiceDocumentLine>,
}

#[derive(Debug, Clone)]
pub struct InvoiceDocumentHeader {
    pub invoice_number: String,
    pub order_number: Option<String>,
    pub customer_name: String,
    pub customer_rif: Option<String>,
    pub status: String,
    pub payment_type: Option<String>,
    pub subtotal: String,
    pub returned_total: String,
    pub notes: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct InvoiceDocumentLine {
    pub product_code: Option<String>,
    pub product_name: String,
    pub quantity: String,
    pub unit_price: String,
    pub line_total: String,
}

#[derive(Debug, Clone)]
pub struct InvoiceListRow {
    pub invoice_number: String,
    pub customer_name: String,
    pub status: String,
    pub total: String,
    pub created_at: String,
}
