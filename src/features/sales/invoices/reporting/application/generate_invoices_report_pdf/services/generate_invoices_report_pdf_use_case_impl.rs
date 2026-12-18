use crate::features::sales::invoices::reporting::application::dto::model::invoice_report_query::InvoiceReportFilter;
use crate::features::sales::invoices::reporting::application::generate_invoices_report_pdf::use_case::generate_invoices_report_pdf_use_case::GenerateInvoicesReportPdfUseCase;
use crate::features::sales::invoices::reporting::application::ports::out::invoice_pdf_port::InvoicePdfPort;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_query_gateway::SalesReportQueryGateway;

pub struct GenerateInvoicesReportPdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}

impl<Q, P> GenerateInvoicesReportPdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}

impl<Q, P> GenerateInvoicesReportPdfUseCase for GenerateInvoicesReportPdfUseCaseImpl<Q, P>
where
    Q: SalesReportQueryGateway,
    P: InvoicePdfPort,
{
    async fn execute(&self, filter: InvoiceReportFilter) -> laravel::Result<Vec<u8>> {
        let rows = self.query.find_invoice_report_rows(&filter).await?;
        Ok(self.pdf.render_invoices_report(&rows))
    }
}
