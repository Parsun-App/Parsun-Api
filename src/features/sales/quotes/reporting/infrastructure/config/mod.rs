use crate::features::sales::quotes::reporting::infrastructure::pdf::quote_pdf_generator::QuotePdfGenerator;
use crate::features::sales::quotes::reporting::infrastructure::persistence::adapters::postgres_quote_report_query_adapter::PostgresQuoteReportQueryAdapter;

pub fn query_gateway() -> PostgresQuoteReportQueryAdapter {
    PostgresQuoteReportQueryAdapter::new()
}
pub fn quote_pdf_generator() -> QuotePdfGenerator {
    QuotePdfGenerator::new()
}
