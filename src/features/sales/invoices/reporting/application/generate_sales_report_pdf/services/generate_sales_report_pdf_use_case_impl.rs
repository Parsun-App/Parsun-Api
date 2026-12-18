use crate::features::sales::invoices::reporting::application::dto::model::sales_report_filter::SalesReportFilter;
use crate::features::sales::invoices::reporting::application::generate_sales_report_pdf::use_case::generate_sales_report_pdf_use_case::GenerateSalesReportPdfUseCase;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_pdf_port::SalesReportPdfPort;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_query_gateway::SalesReportQueryGateway;

pub struct GenerateSalesReportPdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}

impl<Q, P> GenerateSalesReportPdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}

impl<Q, P> GenerateSalesReportPdfUseCase for GenerateSalesReportPdfUseCaseImpl<Q, P>
where
    Q: SalesReportQueryGateway,
    P: SalesReportPdfPort,
{
    async fn execute(&self, filter: SalesReportFilter) -> laravel::Result<Vec<u8>> {
        let rows = self.query.find_sales_rows(&filter).await?;
        Ok(self.pdf.render_sales(&rows, &filter))
    }
}
