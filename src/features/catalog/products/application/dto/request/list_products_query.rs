use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListProductsQuery {
    pub customer_id: Option<Uuid>,
    pub customer_ids: Option<String>,
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
    pub composite: Option<bool>,
    pub low_stock: Option<bool>,
    pub with_stock: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

