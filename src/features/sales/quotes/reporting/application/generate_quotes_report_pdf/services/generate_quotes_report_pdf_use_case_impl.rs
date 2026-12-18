use crate::features::sales::quotes::reporting::application::dto::model::quote_report_query::QuoteReportFilter;
use crate::features::sales::quotes::reporting::application::generate_quotes_report_pdf::use_case::generate_quotes_report_pdf_use_case::GenerateQuotesReportPdfUseCase;
use crate::features::sales::quotes::reporting::application::ports::out::quote_pdf_port::QuotePdfPort;
use crate::features::sales::quotes::reporting::application::ports::out::quote_query_gateway::QuoteQueryGateway;

pub struct GenerateQuotesReportPdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}
impl<Q, P> GenerateQuotesReportPdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}
impl<Q, P> GenerateQuotesReportPdfUseCase for GenerateQuotesReportPdfUseCaseImpl<Q, P>
where
    Q: QuoteQueryGateway,
    P: QuotePdfPort,
{
    async fn execute(&self, filter: QuoteReportFilter) -> laravel::Result<Vec<u8>> {
        let rows = self.query.find_report_rows(&filter).await?;
        Ok(self.pdf.render_report(&rows))
    }
}
