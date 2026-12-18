#[derive(Debug, Clone)]
pub struct OrderReportRow {
    pub order_number: String,
    pub customer_name: String,
    pub status: String,
    pub subtotal: String,
    pub created_at: String,
}
