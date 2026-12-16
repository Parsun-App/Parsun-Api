use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetProductsForPurchaseQuery {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}
