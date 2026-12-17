use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StockGroupBy {
    #[default]
    Warehouse,
    Product,
}

impl StockGroupBy {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "warehouse" | "almacen" | "almacén" => Some(Self::Warehouse),
            "product" | "producto" => Some(Self::Product),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StockPdfQuery {
    pub warehouse_ids: Vec<Uuid>,
    pub category_ids: Vec<Uuid>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
    pub group_by: StockGroupBy,
}
