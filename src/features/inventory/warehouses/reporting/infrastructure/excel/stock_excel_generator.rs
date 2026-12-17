use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockGroupBy;
use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_excel_port::StockExcelPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::xlsx;
use rust_xlsxwriter::FormatAlign;

#[derive(Clone, Default)]
pub struct StockExcelGenerator;

impl StockExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl StockExcelPort for StockExcelGenerator {
    fn generate_excel(&self, items: &[StockReportResponse], group_by: StockGroupBy) -> Vec<u8> {
        let headers = [
            messages::text("inventory.warehouses.reports.sku"),
            messages::text("inventory.warehouses.reports.product"),
            messages::text("inventory.warehouses.reports.category"),
            messages::text("inventory.warehouses.reports.warehouse"),
            messages::text("inventory.warehouses.reports.stock"),
            messages::text("inventory.warehouses.reports.price"),
            messages::text("inventory.warehouses.reports.totalValue"),
        ];
        let mut sorted: Vec<&StockReportResponse> = items.iter().collect();
        match group_by {
            StockGroupBy::Warehouse => sorted.sort_by_cached_key(|item| {
                (
                    item.warehouse_name.to_lowercase(),
                    item.category_name.to_lowercase(),
                    item.product_name.to_lowercase(),
                    item.sku.to_lowercase(),
                )
            }),
            StockGroupBy::Product => sorted.sort_by_cached_key(|item| {
                (
                    item.category_name.to_lowercase(),
                    item.product_name.to_lowercase(),
                    item.sku.to_lowercase(),
                    item.warehouse_name.to_lowercase(),
                )
            }),
        }
        let rows = sorted
            .into_iter()
            .map(|item| {
                vec![
                    item.sku.clone(),
                    item.product_name.clone(),
                    item.category_name.clone(),
                    item.warehouse_name.clone(),
                    messages::decimal_es(item.quantity, 2),
                    format!("$ {}", messages::decimal_es(item.purchase_price, 2)),
                    format!("$ {}", messages::decimal_es(item.quantity * item.purchase_price, 2)),
                ]
            })
            .collect::<Vec<_>>();
        xlsx::render_aligned(
            &headers,
            &rows,
            &[
                FormatAlign::Left,
                FormatAlign::Left,
                FormatAlign::Left,
                FormatAlign::Left,
                FormatAlign::Right,
                FormatAlign::Right,
                FormatAlign::Right,
            ],
        )
    }
}
