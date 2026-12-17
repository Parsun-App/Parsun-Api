use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_data::PurchaseReportData;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_filter::PurchaseReportFilter;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_row::PurchaseReportRow;

#[allow(async_fn_in_trait)]
pub trait PurchaseReportQueryGateway {
    async fn find(&self, id: Uuid) -> Result<PurchaseReportData, PurchaseError>;
    async fn find_all(
        &self,
        filter: &PurchaseReportFilter,
    ) -> Result<Vec<PurchaseReportRow>, PurchaseError>;
}
