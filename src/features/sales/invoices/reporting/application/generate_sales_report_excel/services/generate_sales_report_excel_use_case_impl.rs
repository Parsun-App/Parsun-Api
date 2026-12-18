use crate::features::sales::invoices::reporting::application::dto::model::sales_report_filter::SalesReportFilter;
use crate::features::sales::invoices::reporting::application::generate_sales_report_excel::use_case::generate_sales_report_excel_use_case::GenerateSalesReportExcelUseCase;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_excel_port::SalesReportExcelPort;
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_query_gateway::SalesReportQueryGateway;

pub struct GenerateSalesReportExcelUseCaseImpl<Q, X> {
    query: Q,
    excel: X,
}

impl<Q, X> GenerateSalesReportExcelUseCaseImpl<Q, X> {
    pub fn new(query: Q, excel: X) -> Self {
        Self { query, excel }
    }
}

impl<Q, X> GenerateSalesReportExcelUseCase for GenerateSalesReportExcelUseCaseImpl<Q, X>
where
    Q: SalesReportQueryGateway,
    X: SalesReportExcelPort,
{
    async fn execute(&self, filter: SalesReportFilter) -> laravel::Result<Vec<u8>> {
        let rows = self.query.find_sales_rows(&filter).await?;
        Ok(self.excel.render_sales(&rows))
    }
}
