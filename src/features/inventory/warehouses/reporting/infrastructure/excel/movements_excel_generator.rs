use crate::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::movements_excel_port::MovementsExcelPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::xlsx;

#[derive(Clone, Default)]
pub struct MovementsExcelGenerator;

impl MovementsExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl MovementsExcelPort for MovementsExcelGenerator {
    fn generate_excel(&self, items: &[MovementReportResponse]) -> Vec<u8> {
        let headers = [
            messages::text("inventory.warehouses.reports.date"),
            messages::text("inventory.warehouses.reports.warehouse"),
            messages::text("inventory.warehouses.reports.product"),
            messages::text("inventory.warehouses.reports.sku"),
            messages::text("inventory.warehouses.reports.type"),
            messages::text("inventory.warehouses.reports.quantity"),
            messages::text("inventory.warehouses.reports.previousStock"),
            messages::text("inventory.warehouses.reports.newStock"),
            messages::text("inventory.warehouses.reports.notes"),
        ];
        let rows = items
            .iter()
            .map(|item| {
                vec![
                    item.created_at.clone(),
                    item.warehouse_name.clone(),
                    item.product_name.clone(),
                    item.sku.clone(),
                    messages::code(&item.movement_type),
                    messages::decimal_es(item.quantity, 2),
                    messages::decimal_es(item.previous_stock, 2),
                    messages::decimal_es(item.new_stock, 2),
                    item.notes.clone().unwrap_or_else(|| "-".to_owned()),
                ]
            })
            .collect::<Vec<_>>();
        xlsx::render(&headers, &rows)
    }
}
