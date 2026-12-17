use uuid::Uuid;

#[derive(Debug, Clone, Default)]
pub struct PurchaseReportFilter {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub supplier_id: Option<Uuid>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
}
