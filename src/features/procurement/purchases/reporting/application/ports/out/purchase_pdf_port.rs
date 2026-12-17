use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_data::PurchaseReportData;

pub trait PurchasePdfPort {
    fn generate_pdf(&self, data: &PurchaseReportData) -> Result<Vec<u8>, PurchaseError>;
}
