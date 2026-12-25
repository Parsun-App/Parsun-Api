use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetProductByCodeQuery {
    pub code: String,
    pub customer_id: Option<Uuid>,
}
