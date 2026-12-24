use crate::features::partners::customers::balance::reporting::application::dto::response::balance_movement_report_response::BalanceMovementReportResponse;

pub trait BalanceMovementReportPdfPort {
    fn generate_pdf(&self, items: &[BalanceMovementReportResponse]) -> Vec<u8>;
}
