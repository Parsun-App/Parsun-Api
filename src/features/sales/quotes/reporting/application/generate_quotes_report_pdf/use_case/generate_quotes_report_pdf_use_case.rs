use crate::features::sales::quotes::reporting::application::dto::model::quote_report_query::QuoteReportFilter;

#[allow(async_fn_in_trait)]
pub trait GenerateQuotesReportPdfUseCase {
    async fn execute(&self, filter: QuoteReportFilter) -> laravel::Result<Vec<u8>>;
}
