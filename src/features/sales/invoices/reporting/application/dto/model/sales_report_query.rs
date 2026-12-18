use laravel::prelude::*;
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct SalesReportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_ids: Option<Vec<Uuid>>,
    pub limit: Option<i64>,
    pub group_by: Option<String>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct TopProductsReportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub category_ids: Option<Vec<Uuid>>,
    pub limit: Option<i64>,
}
