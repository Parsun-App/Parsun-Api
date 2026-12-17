use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListLowStockQuery {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
    pub composite: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
}
