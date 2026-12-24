use crate::features::partners::customers::balance::reporting::application::dto::response::balance_movement_report_response::BalanceMovementReportResponse;

pub trait BalanceMovementReportExcelPort {
    fn generate_excel(&self, items: &[BalanceMovementReportResponse]) -> Vec<u8>;
}
