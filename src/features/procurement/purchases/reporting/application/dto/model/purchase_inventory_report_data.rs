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
        let mut by_product: HashMap<(&str, &str, &str), Vec<&PurchaseInventoryReportRow>> =
            HashMap::new();
        for row in &self.rows {
            by_product
                .entry((
                    row.product_code.as_str(),
                    row.product_name.as_str(),
                    row.category_name.as_str(),
                ))
                .or_default()
                .push(row);
        }
        let mut grouped: Vec<Vec<&PurchaseInventoryReportRow>> = by_product.into_values().collect();
        grouped.sort_by_cached_key(|warehouses| {
            let first = warehouses[0];
            (
                first.category_name.to_lowercase(),
                first.product_name.to_lowercase(),
                first.product_code.to_lowercase(),
            )
        });
        grouped
            .into_iter()
            .map(|warehouses| {
                let first = warehouses[0];
                PurchaseInventoryReportGroup {
                    product_code: first.product_code.clone(),
                    product_name: first.product_name.clone(),
                    category_name: first.category_name.clone(),
                    stock: warehouses.iter().map(|row| row.stock).sum(),
                    minimum_stock: warehouses.iter().map(|row| row.minimum_stock).sum(),
                    manufacturing: warehouses.iter().map(|row| row.manufacturing).sum(),
                    sent: warehouses.iter().map(|row| row.sent).sum(),
                    receiving: warehouses.iter().map(|row| row.receiving).sum(),
                    confirmed: warehouses.iter().map(|row| row.confirmed).sum(),
                    returned: warehouses.iter().map(|row| row.returned).sum(),
                    warehouses: warehouses.into_iter().cloned().collect(),
                }
            })
            .collect()
    }
}
