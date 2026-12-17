use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::PurchaseInventoryReportData;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::PurchaseInventoryGroupBy;

pub trait PurchaseInventoryReportExcelPort {
    fn generate_excel(
        &self,
        data: &PurchaseInventoryReportData,
        group_by: PurchaseInventoryGroupBy,
    ) -> Result<Vec<u8>, PurchaseError>;
}
