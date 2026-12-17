use std::collections::HashMap;

use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_group::PurchaseInventoryReportGroup;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_row::PurchaseInventoryReportRow;

#[derive(Debug, Clone)]
pub struct PurchaseInventoryReportTotals {
    pub stock: f64,
    pub minimum_stock: f64,
    pub manufacturing: f64,
    pub sent: f64,
    pub receiving: f64,
    pub confirmed: f64,
    pub returned: f64,
}

#[derive(Debug, Clone)]
pub struct PurchaseInventoryReportData {
    pub rows: Vec<PurchaseInventoryReportRow>,
    pub totals: PurchaseInventoryReportTotals,
}

impl PurchaseInventoryReportData {
    pub fn groups(&self) -> Vec<PurchaseInventoryReportGroup> {
        let mut order: Vec<String> = Vec::new();
        let mut by_product: HashMap<String, Vec<PurchaseInventoryReportRow>> = HashMap::new();
        for row in &self.rows {
            let key = format!(
                "{}|{}|{}",
                row.product_code, row.product_name, row.category_name
            );
            if !by_product.contains_key(&key) {
                order.push(key.clone());
            }
            by_product.entry(key).or_default().push(row.clone());
        }
        order
            .into_iter()
            .filter_map(|key| by_product.remove(&key))
            .map(|warehouses| {
                let first = &warehouses[0];
                PurchaseInventoryReportGroup {
                    product_code: first.product_code.clone(),
                    product_name: first.product_name.clone(),
                    category_name: first.category_name.clone(),
                    stock: warehouses.iter().map(|r| r.stock).sum(),
                    minimum_stock: warehouses.iter().map(|r| r.minimum_stock).sum(),
                    manufacturing: warehouses.iter().map(|r| r.manufacturing).sum(),
                    sent: warehouses.iter().map(|r| r.sent).sum(),
                    receiving: warehouses.iter().map(|r| r.receiving).sum(),
                    confirmed: warehouses.iter().map(|r| r.confirmed).sum(),
                    returned: warehouses.iter().map(|r| r.returned).sum(),
                    warehouses,
                }
            })
            .collect()
    }
}
