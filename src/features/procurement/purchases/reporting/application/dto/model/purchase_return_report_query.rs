use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PurchaseReturnsReportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub supplier_id: Option<Uuid>,
    pub purchase_id: Option<Uuid>,
    pub return_type: Option<String>,
    pub search: Option<String>,
}
