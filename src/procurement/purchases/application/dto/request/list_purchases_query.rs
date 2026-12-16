use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListPurchasesQuery {
    pub from_date: Option<String>,
    pub to_date: Option<String>,
    pub supplier_id: Option<Uuid>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}
