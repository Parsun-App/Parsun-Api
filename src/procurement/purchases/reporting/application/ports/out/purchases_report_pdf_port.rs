use crate::procurement::purchases::domain::exceptions::PurchaseError;
use crate::procurement::purchases::reporting::application::dto::model::purchase_report_row::PurchaseReportRow;

pub trait PurchasesReportPdfPort {
    fn generate_pdf(&self, purchases: &[PurchaseReportRow], mode: &str) -> Result<Vec<u8>, PurchaseError>;
}
