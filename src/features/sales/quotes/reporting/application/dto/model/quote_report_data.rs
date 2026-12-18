#[derive(Debug, Clone)]
pub struct QuoteDocumentData {
    pub header: QuoteDocumentHeader,
    pub lines: Vec<QuoteDocumentLine>,
}

#[derive(Debug, Clone)]
pub struct QuoteDocumentHeader {
    pub quote_number: String,
    pub customer_name: String,
    pub customer_rif: Option<String>,
    pub status: String,
    pub subtotal: String,
    pub notes: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct QuoteDocumentLine {
    pub product_code: Option<String>,
    pub product_name: String,
    pub quantity: String,
    pub unit_price: String,
    pub line_total: String,
}
