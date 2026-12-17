use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_filter::PurchaseReportFilter;
use crate::features::procurement::purchases::reporting::application::generate_purchases_report_pdf::use_case::generate_purchases_report_pdf_use_case::GeneratePurchasesReportPdfUseCase;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_report_query_gateway::PurchaseReportQueryGateway;
use crate::features::procurement::purchases::reporting::application::ports::out::purchases_report_pdf_port::PurchasesReportPdfPort;

pub struct GeneratePurchasesReportPdfUseCaseImpl<Q, P> {
    query: Q,
    purchases_report_pdf: P,
}

impl<Q, P> GeneratePurchasesReportPdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, purchases_report_pdf: P) -> Self {
        Self {
            query,
            purchases_report_pdf,
        }
    }
}

impl<Q, P> GeneratePurchasesReportPdfUseCase for GeneratePurchasesReportPdfUseCaseImpl<Q, P>
where
    Q: PurchaseReportQueryGateway,
    P: PurchasesReportPdfPort,
{
    async fn execute(
        &self,
        filter: PurchaseReportFilter,
        mode: String,
    ) -> Result<Vec<u8>, PurchaseError> {
        let rows = self.query.find_all(&filter).await?;
        let mode = if mode.trim().is_empty() {
            "simple".to_owned()
        } else {
            mode
        };
        self.purchases_report_pdf.generate_pdf(&rows, &mode)
    }
}
