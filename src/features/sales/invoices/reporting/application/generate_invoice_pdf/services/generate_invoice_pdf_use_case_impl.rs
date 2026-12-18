use uuid::Uuid;

use crate::features::sales::invoices::reporting::application::generate_invoice_pdf::use_case::generate_invoice_pdf_use_case::GenerateInvoicePdfUseCase;
use crate::features::sales::invoices::reporting::application::ports::out::invoice_pdf_port::InvoicePdfPort;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_query_gateway::SalesReportQueryGateway;

pub struct GenerateInvoicePdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}

impl<Q, P> GenerateInvoicePdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}

impl<Q, P> GenerateInvoicePdfUseCase for GenerateInvoicePdfUseCaseImpl<Q, P>
where
    Q: SalesReportQueryGateway,
    P: InvoicePdfPort,
{
    async fn execute(&self, id: Uuid) -> laravel::Result<Option<Vec<u8>>> {
        let Some(data) = self.query.find_invoice_document(id).await? else {
            return Ok(None);
        };
        Ok(Some(self.pdf.render_invoice(&data)))
    }
}
