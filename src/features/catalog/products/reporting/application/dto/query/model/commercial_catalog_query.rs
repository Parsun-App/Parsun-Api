use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct CommercialCatalogQuery {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub price_type_id: Option<Uuid>,
    pub active: Option<bool>,
}
