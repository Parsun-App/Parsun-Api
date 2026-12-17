use crate::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::movements_excel_port::MovementsExcelPort;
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
        let headers = ["Date", "Warehouse", "Product", "SKU", "Type", "Quantity", "Previous Stock", "New Stock", "Notes"];
        let rows = items
            .iter()
            .map(|item| {
                vec![
                    item.created_at.clone(),
                    item.warehouse_name.clone(),
                    item.product_name.clone(),
                    item.sku.clone(),
                    item.movement_type.clone(),
                    format!("{}", item.quantity),
                    format!("{}", item.previous_stock),
                    format!("{}", item.new_stock),
                    item.notes.clone().unwrap_or_else(|| "-".to_owned()),
                ]
            })
            .collect::<Vec<_>>();
        xlsx::render(&headers, &rows)
    }
}
