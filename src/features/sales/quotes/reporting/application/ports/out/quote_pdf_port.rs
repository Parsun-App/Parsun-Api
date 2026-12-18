use crate::features::sales::quotes::reporting::application::dto::model::{
    quote_report_data::QuoteDocumentData,
    quote_report_row::QuoteReportRow,
};

pub trait QuotePdfPort {
    fn render_quote(&self, data: &QuoteDocumentData) -> Vec<u8>;
    fn render_report(&self, rows: &[QuoteReportRow]) -> Vec<u8>;
}
