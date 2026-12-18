use crate::features::sales::orders::reporting::application::dto::model::order_report_query::OrderReportFilter;
use crate::features::sales::orders::reporting::application::generate_orders_report_pdf::use_case::generate_orders_report_pdf_use_case::GenerateOrdersReportPdfUseCase;
use crate::features::sales::orders::reporting::application::ports::out::order_pdf_port::OrderPdfPort;
use crate::features::sales::orders::reporting::application::ports::out::order_query_gateway::OrderQueryGateway;

pub struct GenerateOrdersReportPdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}
impl<Q, P> GenerateOrdersReportPdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}
impl<Q, P> GenerateOrdersReportPdfUseCase for GenerateOrdersReportPdfUseCaseImpl<Q, P>
where
    Q: OrderQueryGateway,
    P: OrderPdfPort,
{
    async fn execute(&self, filter: OrderReportFilter) -> laravel::Result<Vec<u8>> {
        let rows = self.query.find_report_rows(&filter).await?;
        Ok(self.pdf.render_report(&rows))
    }
}
