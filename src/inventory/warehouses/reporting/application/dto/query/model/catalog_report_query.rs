use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CatalogReportQuery {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
    pub composite: Option<bool>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
    pub page: i64,
    pub size: i64,
}
