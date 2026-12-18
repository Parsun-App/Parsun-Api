#[derive(Debug, Clone)]
pub struct QuoteReportRow {
    pub quote_number: String,
    pub customer_name: String,
    pub status: String,
    pub subtotal: String,
    pub created_at: String,
}
