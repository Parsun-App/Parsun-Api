use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CatalogGroupBy {
    #[default]
    Warehouse,
    Product,
}

impl CatalogGroupBy {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "product" | "producto" => Some(Self::Product),
            "warehouse" | "almacen" | "almacén" => Some(Self::Warehouse),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CatalogPdfQuery {
    pub search: Option<String>,
    pub category_ids: Vec<Uuid>,
    pub warehouse_ids: Vec<Uuid>,
    pub composite: Option<bool>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
    pub group_by: CatalogGroupBy,
}
