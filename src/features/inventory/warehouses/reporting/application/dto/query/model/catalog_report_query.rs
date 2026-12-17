use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CatalogReportQuery {
    pub search: Option<String>,
    pub category_ids: Vec<Uuid>,
    pub warehouse_ids: Vec<Uuid>,
    pub composite: Option<bool>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
    pub page: i64,
    pub size: i64,
}
