use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::PurchaseInventoryReportData;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::PurchaseInventoryReportFilter;

#[allow(async_fn_in_trait)]
pub trait PurchaseInventoryReportQueryGateway {
    async fn find(
        &self,
        filter: &PurchaseInventoryReportFilter,
    ) -> Result<PurchaseInventoryReportData, PurchaseError>;
}
