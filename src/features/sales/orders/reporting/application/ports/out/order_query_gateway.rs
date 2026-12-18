use uuid::Uuid;

use crate::features::sales::orders::reporting::application::dto::model::{
    order_report_data::OrderDocumentData,
    order_report_query::OrderReportFilter,
    order_report_row::OrderReportRow,
};

#[allow(async_fn_in_trait)]
pub trait OrderQueryGateway {
    async fn find_order_document(&self, id: Uuid) -> laravel::Result<Option<OrderDocumentData>>;
    async fn find_report_rows(&self, filter: &OrderReportFilter) -> laravel::Result<Vec<OrderReportRow>>;
}
