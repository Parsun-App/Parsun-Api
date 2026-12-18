use crate::features::sales::invoices::reporting::application::dto::model::sales_report_filter::TopProductsReportFilter;

#[allow(async_fn_in_trait)]
pub trait GenerateTopProductsReportPdfUseCase {
    async fn execute(&self, filter: TopProductsReportFilter) -> laravel::Result<Vec<u8>>;
}
