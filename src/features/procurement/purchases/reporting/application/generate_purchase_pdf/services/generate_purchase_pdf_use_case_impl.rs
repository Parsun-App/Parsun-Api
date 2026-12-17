use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::generate_purchase_pdf::use_case::generate_purchase_pdf_use_case::GeneratePurchasePdfUseCase;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_pdf_port::PurchasePdfPort;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_report_query_gateway::PurchaseReportQueryGateway;

pub struct GeneratePurchasePdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}

impl<Q, P> GeneratePurchasePdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}

impl<Q, P> GeneratePurchasePdfUseCase for GeneratePurchasePdfUseCaseImpl<Q, P>
where
    Q: PurchaseReportQueryGateway,
    P: PurchasePdfPort,
{
    async fn execute(&self, id: Uuid) -> Result<Vec<u8>, PurchaseError> {
        let data = self.query.find(id).await?;
        self.pdf.generate_pdf(&data)
    }
}
