use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct MovementsReportQueryParams {
    pub warehouse_id: Option<String>,
    pub product_id: Option<String>,
    pub movement_type: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}
