use crate::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;

pub trait MovementsExcelPort {
    fn generate_excel(&self, items: &[MovementReportResponse]) -> Vec<u8>;
}
