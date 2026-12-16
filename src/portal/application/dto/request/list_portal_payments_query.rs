#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListPortalPaymentsQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    #[serde(rename = "type")]
    pub payment_type: Option<String>,
    pub status: Option<String>,
    pub search: Option<String>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}
