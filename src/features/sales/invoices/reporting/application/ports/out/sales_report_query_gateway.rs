use uuid::Uuid;

use crate::features::sales::invoices::reporting::application::dto::model::{
    invoice_report_model::{InvoiceDocumentData, InvoiceListRow},
    invoice_report_query::InvoiceReportFilter,
    sales_report_filter::{SalesReportFilter, TopProductsReportFilter},
    sales_report_row::{SalesReportRow, TopProductReportRow},
};

#[allow(async_fn_in_trait)]
pub trait SalesReportQueryGateway {
    async fn find_sales_rows(&self, filter: &SalesReportFilter) -> laravel::Result<Vec<SalesReportRow>>;
    async fn find_top_product_rows(
        &self,
        filter: &TopProductsReportFilter,
    ) -> laravel::Result<Vec<TopProductReportRow>>;
    async fn find_invoice_report_rows(
        &self,
        filter: &InvoiceReportFilter,
    ) -> laravel::Result<Vec<InvoiceListRow>>;
    async fn find_invoice_document(
        &self,
        id: Uuid,
    ) -> laravel::Result<Option<InvoiceDocumentData>>;
}
