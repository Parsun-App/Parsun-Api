use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::PurchaseInventoryReportData;

pub trait PurchaseInventoryReportPdfPort {
    fn generate_pdf(&self, data: &PurchaseInventoryReportData) -> Result<Vec<u8>, PurchaseError>;
}
