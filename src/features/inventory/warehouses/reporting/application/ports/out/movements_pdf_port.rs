use crate::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;

pub trait MovementsPdfPort {
    fn generate_pdf(&self, items: &[MovementReportResponse]) -> Vec<u8>;
}
