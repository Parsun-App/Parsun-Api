use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ReturnsReportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub return_type: Option<String>,
    pub search: Option<String>,
}
