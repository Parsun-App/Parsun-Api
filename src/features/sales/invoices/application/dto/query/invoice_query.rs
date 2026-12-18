use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListInvoicesQuery {
    pub from_date: Option<String>,
    pub to_date: Option<String>,
    pub customer_id: Option<Uuid>,
    pub search: Option<String>,
    pub status: Option<Vec<String>>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub return_status: Option<Vec<String>>,
    pub due_status: Option<String>,
    pub payment_type: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}
