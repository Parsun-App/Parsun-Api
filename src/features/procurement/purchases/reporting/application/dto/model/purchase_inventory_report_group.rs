use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_row::PurchaseInventoryReportRow;

#[derive(Debug, Clone)]
pub struct PurchaseInventoryReportGroup {
    pub product_code: String,
    pub product_name: String,
    pub category_name: String,
    pub stock: f64,
    pub minimum_stock: f64,
    pub manufacturing: f64,
    pub sent: f64,
    pub receiving: f64,
    pub confirmed: f64,
    pub returned: f64,
    pub warehouses: Vec<PurchaseInventoryReportRow>,
}
