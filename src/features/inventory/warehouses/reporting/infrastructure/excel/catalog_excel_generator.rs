use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_excel_row::CatalogExcelRow;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_excel_port::CatalogExcelPort;
use rust_xlsxwriter::FormatAlign;

use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::xlsx;

#[derive(Clone, Default)]
pub struct CatalogExcelGenerator;

impl CatalogExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl CatalogExcelPort for CatalogExcelGenerator {
    fn generate_excel(&self, items: &[CatalogExcelRow]) -> Vec<u8> {
        let headers = [
            messages::text("inventory.warehouses.reports.sku"),
            messages::text("inventory.warehouses.reports.product"),
            messages::text("inventory.warehouses.reports.category"),
            messages::text("inventory.warehouses.reports.warehouse"),
            messages::text("inventory.warehouses.reports.stock"),
        ];
        let rows = items
            .iter()
            .map(|item| {
                vec![
                    item.sku.clone(),
                    item.product_name.clone(),
                    item.category_name.clone(),
                    item.warehouse_name.clone(),
                    messages::decimal_es(item.stock, 2),
                ]
            })
            .collect::<Vec<_>>();
        xlsx::render_aligned(&headers, &rows, &[FormatAlign::Left, FormatAlign::Left, FormatAlign::Left, FormatAlign::Left, FormatAlign::Right])
    }
}
