use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::PurchaseInventoryReportFilter;

#[allow(async_fn_in_trait)]
pub trait GeneratePurchaseInventoryReportExcelUseCase {
    async fn execute(
        &self,
        filter: PurchaseInventoryReportFilter,
    ) -> Result<Vec<u8>, PurchaseError>;
}
