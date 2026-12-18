use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct AccountsPayablePdfQuery {
    pub supplier_id: Option<Uuid>,
    pub overdue_only: Option<bool>,
}
