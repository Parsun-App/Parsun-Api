use laravel::numeric::Decimal;
use uuid::Uuid;

use super::order_line::OrderLine;

#[derive(Debug, Clone)]
pub struct Order {
    pub id: Uuid,
    pub order_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub subtotal: Decimal,
    pub invoice_id: Option<Uuid>,
    pub invoice_number: Option<String>,
    pub cancelled_at: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub stock_assigned: bool,
    pub line_count: i64,
    pub lines: Vec<OrderLine>,
}
