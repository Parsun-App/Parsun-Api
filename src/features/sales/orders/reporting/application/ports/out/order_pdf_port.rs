use crate::features::sales::orders::reporting::application::dto::model::{
    order_report_data::OrderDocumentData,
    order_report_row::OrderReportRow,
};

pub trait OrderPdfPort {
    fn render_order(&self, data: &OrderDocumentData) -> Vec<u8>;
    fn render_report(&self, rows: &[OrderReportRow]) -> Vec<u8>;
}
