use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ProductTransactionsQuery {
    pub customer_id: Option<Uuid>,
    pub customer_ids: Option<String>,
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub composite: Option<bool>,
    pub with_stock: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}
