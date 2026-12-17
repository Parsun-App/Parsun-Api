use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_excel_port::StockExcelPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::xlsx;

#[derive(Clone, Default)]
pub struct StockExcelGenerator;

impl StockExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl StockExcelPort for StockExcelGenerator {
    fn generate_excel(&self, items: &[StockReportResponse]) -> Vec<u8> {
        let headers = ["Warehouse", "Product", "SKU", "Category", "Current Stock", "Status"];
        let rows = items
            .iter()
            .map(|item| {
                vec![
                    item.warehouse_name.clone(),
                    item.product_name.clone(),
                    item.sku.clone(),
                    item.category_name.clone(),
                    messages::decimal_es(item.quantity, 2),
                    item.status.clone(),
                ]
            })
            .collect::<Vec<_>>();
        xlsx::render(&headers, &rows)
    }
}
