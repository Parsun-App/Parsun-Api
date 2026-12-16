use crate::procurement::purchases::domain::exceptions::PurchaseError;
use crate::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::PurchaseInventoryReportData;

pub trait PurchaseInventoryReportExcelPort {
    fn generate_excel(&self, data: &PurchaseInventoryReportData) -> Result<Vec<u8>, PurchaseError>;
}
