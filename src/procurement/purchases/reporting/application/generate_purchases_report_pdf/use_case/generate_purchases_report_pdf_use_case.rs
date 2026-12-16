use crate::procurement::purchases::domain::exceptions::PurchaseError;
use crate::procurement::purchases::reporting::application::dto::model::purchase_report_filter::PurchaseReportFilter;

#[allow(async_fn_in_trait)]
pub trait GeneratePurchasesReportPdfUseCase {
    async fn execute(
        &self,
        filter: PurchaseReportFilter,
        mode: String,
    ) -> Result<Vec<u8>, PurchaseError>;
}
