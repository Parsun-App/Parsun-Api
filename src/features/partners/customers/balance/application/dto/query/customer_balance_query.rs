use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetTransactionsQuery {
    pub page: Option<i64>,
    pub size: Option<i64>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
}
