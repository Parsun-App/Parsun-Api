use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PurchaseInventoryGroupBy {
    #[default]
    Warehouse,
    Product,
}

impl PurchaseInventoryGroupBy {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "warehouse" | "almacen" | "almacén" => Some(Self::Warehouse),
            "product" | "producto" => Some(Self::Product),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PurchaseInventoryReportFilter {
    pub warehouse_ids: Vec<Uuid>,
    pub category_ids: Vec<Uuid>,
    pub search: String,
    pub group_by: PurchaseInventoryGroupBy,
}

impl PurchaseInventoryReportFilter {
    pub fn new(warehouse_ids: Vec<Uuid>, category_ids: Vec<Uuid>, search: Option<String>) -> Self {
        Self {
            warehouse_ids,
            category_ids,
            search: search.unwrap_or_default().trim().to_owned(),
            group_by: PurchaseInventoryGroupBy::Warehouse,
        }
    }

    pub fn with_group_by(mut self, group_by: PurchaseInventoryGroupBy) -> Self {
        self.group_by = group_by;
        self
    }
}
