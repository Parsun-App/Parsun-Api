use crate::features::sales::invoices::reporting::application::dto::model::sales_report_filter::TopProductsReportFilter;
use crate::features::sales::invoices::reporting::application::generate_top_products_report_pdf::use_case::generate_top_products_report_pdf_use_case::GenerateTopProductsReportPdfUseCase;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_pdf_port::SalesReportPdfPort;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_query_gateway::SalesReportQueryGateway;

pub struct GenerateTopProductsReportPdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}

impl<Q, P> GenerateTopProductsReportPdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}

impl<Q, P> GenerateTopProductsReportPdfUseCase for GenerateTopProductsReportPdfUseCaseImpl<Q, P>
where
    Q: SalesReportQueryGateway,
    P: SalesReportPdfPort,
{
    async fn execute(&self, filter: TopProductsReportFilter) -> laravel::Result<Vec<u8>> {
        let rows = self.query.find_top_product_rows(&filter).await?;
        Ok(self.pdf.render_top_products(&rows, &filter))
    }
}
