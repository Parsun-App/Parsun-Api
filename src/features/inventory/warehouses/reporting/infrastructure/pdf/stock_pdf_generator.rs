use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_pdf_port::StockPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

#[derive(Clone, Default)]
pub struct StockPdfGenerator;
impl StockPdfGenerator { pub fn new() -> Self { Self } }

impl StockPdfPort for StockPdfGenerator {
    fn generate_pdf(&self, items: &[StockReportResponse]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("inventory.warehouses.reports.warehouse"), 2.5, Align::Left),
            Column::new(messages::text("inventory.warehouses.reports.product"), 3.0, Align::Left),
            Column::new(messages::text("inventory.warehouses.reports.sku"), 1.5, Align::Center),
            Column::new(messages::text("inventory.warehouses.reports.category"), 2.0, Align::Left),
            Column::new(messages::text("inventory.warehouses.reports.currentStock"), 1.5, Align::Right),
            Column::new(messages::text("inventory.warehouses.reports.status"), 1.5, Align::Center),
        ];
        let rows = items.iter().map(|item| vec![
            item.warehouse_name.clone(),
            item.product_name.clone(),
            item.sku.clone(),
            item.category_name.clone(),
            messages::quantity(item.quantity, &item.base_unit),
            messages::code(&item.status),
        ]).collect::<Vec<_>>();
        let subtitle = format!("{}{}", messages::text("inventory.warehouses.reports.generatedOn"), messages::today_dd_mm_yyyy());
        let trailing = vec![format!("{}{}", messages::text("inventory.warehouses.reports.totalListedProducts"), items.len())];
        pdf::render_table(&messages::text("inventory.warehouses.reports.warehouseStock"), Some(&subtitle), &columns, &rows, &trailing)
    }
}
