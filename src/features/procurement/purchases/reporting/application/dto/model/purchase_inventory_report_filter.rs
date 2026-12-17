use uuid::Uuid;

#[derive(Debug, Clone, Default)]
pub struct PurchaseInventoryReportFilter {
    pub warehouse_ids: Vec<Uuid>,
    pub category_ids: Vec<Uuid>,
    pub search: String,
}

impl PurchaseInventoryReportFilter {
    pub fn new(warehouse_ids: Vec<Uuid>, category_ids: Vec<Uuid>, search: Option<String>) -> Self {
        Self {
            warehouse_ids,
            category_ids,
            search: search.unwrap_or_default().trim().to_owned(),
        }
    }
}
