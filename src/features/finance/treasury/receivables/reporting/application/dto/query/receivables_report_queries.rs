use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct AccountsReceivablePdfQuery {
    pub customer_id: Option<Uuid>,
    pub overdue_only: Option<bool>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct CollectionsPdfQuery {
    pub customer_id: Option<Uuid>,
    pub aging_from: Option<String>,
}
