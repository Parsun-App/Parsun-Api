use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListPortalOrdersQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}
