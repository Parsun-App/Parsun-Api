use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_pdf_port::CatalogPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

#[derive(Clone, Default)]
pub struct CatalogPdfGenerator;
impl CatalogPdfGenerator { pub fn new() -> Self { Self } }

impl CatalogPdfPort for CatalogPdfGenerator {
    fn generate_pdf(&self, items: &[CatalogReportResponse]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("inventory.warehouses.reports.product"), 3.0, Align::Left),
            Column::new(messages::text("inventory.warehouses.reports.sku"), 2.0, Align::Center),
            Column::new(messages::text("inventory.warehouses.reports.category"), 2.0, Align::Left),
            Column::new(messages::text("inventory.warehouses.reports.warehouse"), 2.0, Align::Left),
            Column::new(messages::text("inventory.warehouses.reports.type"), 1.5, Align::Center),
            Column::new(messages::text("inventory.warehouses.reports.stock"), 1.5, Align::Right),
            Column::new(messages::text("inventory.warehouses.reports.status"), 1.5, Align::Center),
        ];
        let rows = items.iter().map(|item| vec![
            item.product_name.clone(),
            item.sku.clone(),
            item.category_name.clone(),
            if item.warehouse_name.trim().is_empty() { "-".to_owned() } else { item.warehouse_name.clone() },
            if item.composite { messages::text("inventory.warehouses.reports.composite").to_owned() } else { messages::text("inventory.warehouses.reports.simple").to_owned() },
            messages::quantity(item.quantity, &item.base_unit),
            if item.active { messages::text("inventory.warehouses.reports.active").to_owned() } else { messages::text("inventory.warehouses.reports.inactive").to_owned() },
        ]).collect::<Vec<_>>();
        let subtitle = format!("{}{}", messages::text("inventory.warehouses.reports.generatedOn"), messages::today_dd_mm_yyyy());
        pdf::render_table(&messages::text("inventory.warehouses.reports.productsReport"), Some(&subtitle), &columns, &rows, &[])
    }
}
