use crate::features::sales::invoices::reporting::application::dto::model::invoice_report_model::{
    InvoiceDocumentData, InvoiceListRow,
};

pub trait InvoicePdfPort {
    fn render_invoice(&self, data: &InvoiceDocumentData) -> Vec<u8>;
    fn render_invoices_report(&self, rows: &[InvoiceListRow]) -> Vec<u8>;
}
