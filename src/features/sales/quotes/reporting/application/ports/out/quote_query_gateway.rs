use uuid::Uuid;

use crate::features::sales::quotes::reporting::application::dto::model::{
    quote_report_data::QuoteDocumentData,
    quote_report_query::QuoteReportFilter,
    quote_report_row::QuoteReportRow,
};

#[allow(async_fn_in_trait)]
pub trait QuoteQueryGateway {
    async fn find_quote_document(&self, id: Uuid) -> laravel::Result<Option<QuoteDocumentData>>;
    async fn find_report_rows(&self, filter: &QuoteReportFilter) -> laravel::Result<Vec<QuoteReportRow>>;
}
