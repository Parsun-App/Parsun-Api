use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct StockPdfQuery {
    pub warehouse_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
}
