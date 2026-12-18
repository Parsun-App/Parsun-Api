use crate::features::sales::orders::reporting::application::dto::model::order_report_query::OrderReportFilter;

#[allow(async_fn_in_trait)]
pub trait GenerateOrdersReportPdfUseCase {
    async fn execute(&self, filter: OrderReportFilter) -> laravel::Result<Vec<u8>>;
}
