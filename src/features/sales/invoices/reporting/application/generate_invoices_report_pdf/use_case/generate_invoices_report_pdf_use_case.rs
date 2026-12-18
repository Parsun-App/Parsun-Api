use crate::features::sales::invoices::reporting::application::dto::model::invoice_report_query::InvoiceReportFilter;

#[allow(async_fn_in_trait)]
pub trait GenerateInvoicesReportPdfUseCase {
    async fn execute(&self, filter: InvoiceReportFilter) -> laravel::Result<Vec<u8>>;
}
