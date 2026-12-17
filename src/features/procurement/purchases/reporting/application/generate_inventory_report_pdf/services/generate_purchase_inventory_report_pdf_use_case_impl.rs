use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::PurchaseInventoryReportFilter;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_pdf::use_case::generate_purchase_inventory_report_pdf_use_case::GeneratePurchaseInventoryReportPdfUseCase;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_pdf_port::PurchaseInventoryReportPdfPort;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_query_gateway::PurchaseInventoryReportQueryGateway;

pub struct GeneratePurchaseInventoryReportPdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}

impl<Q, P> GeneratePurchaseInventoryReportPdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}

impl<Q, P> GeneratePurchaseInventoryReportPdfUseCase for GeneratePurchaseInventoryReportPdfUseCaseImpl<Q, P>
where
    Q: PurchaseInventoryReportQueryGateway,
    P: PurchaseInventoryReportPdfPort,
{
    async fn execute(
        &self,
        filter: PurchaseInventoryReportFilter,
    ) -> Result<Vec<u8>, PurchaseError> {
        let group_by = filter.group_by;
        let data = self.query.find(&filter).await?;
        self.pdf.generate_pdf(&data, group_by)
    }
}
