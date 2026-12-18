use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListQuotesQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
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

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct QuoteWarehousesQuery {
    pub customer_id: Uuid,
}
