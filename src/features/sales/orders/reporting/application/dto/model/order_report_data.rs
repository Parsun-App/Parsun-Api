use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct OrderDocumentData {
    pub header: OrderDocumentHeader,
    pub lines: Vec<OrderDocumentLine>,
}

#[derive(Debug, Clone)]
pub struct OrderDocumentHeader {
    pub order_number: String,
    pub customer_name: String,
    pub customer_rif: Option<String>,
    pub status: String,
    pub subtotal: String,
    pub notes: Option<String>,
    pub invoice_number: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct OrderDocumentLine {
    pub product_code: Option<String>,
    pub product_name: String,
    pub quantity: String,
    pub unit_price: String,
    pub line_total: String,
}

#[allow(dead_code)]
pub type OrderId = Uuid;
