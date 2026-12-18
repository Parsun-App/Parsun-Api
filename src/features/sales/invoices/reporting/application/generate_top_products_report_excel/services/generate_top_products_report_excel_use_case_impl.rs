use crate::features::sales::invoices::reporting::application::dto::model::sales_report_filter::TopProductsReportFilter;
use crate::features::sales::invoices::reporting::application::generate_top_products_report_excel::use_case::generate_top_products_report_excel_use_case::GenerateTopProductsReportExcelUseCase;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_excel_port::SalesReportExcelPort;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_query_gateway::SalesReportQueryGateway;

pub struct GenerateTopProductsReportExcelUseCaseImpl<Q, X> {
    query: Q,
    excel: X,
}

impl<Q, X> GenerateTopProductsReportExcelUseCaseImpl<Q, X> {
    pub fn new(query: Q, excel: X) -> Self {
        Self { query, excel }
    }
}

impl<Q, X> GenerateTopProductsReportExcelUseCase for GenerateTopProductsReportExcelUseCaseImpl<Q, X>
where
    Q: SalesReportQueryGateway,
    X: SalesReportExcelPort,
{
    async fn execute(&self, filter: TopProductsReportFilter) -> laravel::Result<Vec<u8>> {
        let rows = self.query.find_top_product_rows(&filter).await?;
        Ok(self.excel.render_top_products(&rows))
    }
}
