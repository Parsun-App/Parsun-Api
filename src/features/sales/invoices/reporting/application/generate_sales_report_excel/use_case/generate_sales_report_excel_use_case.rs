use crate::features::sales::invoices::reporting::application::dto::model::sales_report_filter::SalesReportFilter;

#[allow(async_fn_in_trait)]
pub trait GenerateSalesReportExcelUseCase {
    async fn execute(&self, filter: SalesReportFilter) -> laravel::Result<Vec<u8>>;
}
