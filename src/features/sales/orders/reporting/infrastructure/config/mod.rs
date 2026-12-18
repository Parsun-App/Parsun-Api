use crate::features::sales::orders::reporting::infrastructure::pdf::order_pdf_generator::OrderPdfGenerator;
use crate::features::sales::orders::reporting::infrastructure::persistence::adapters::postgres_order_report_query_adapter::PostgresOrderReportQueryAdapter;

pub fn query_gateway() -> PostgresOrderReportQueryAdapter {
    PostgresOrderReportQueryAdapter::new()
}
pub fn order_pdf_generator() -> OrderPdfGenerator {
    OrderPdfGenerator::new()
}
