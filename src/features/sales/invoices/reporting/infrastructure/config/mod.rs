use crate::features::sales::invoices::reporting::infrastructure::excel::sales_report_excel_generator::SalesReportExcelGenerator;
use crate::features::sales::invoices::reporting::infrastructure::pdf::invoice_pdf_generator::InvoicePdfGenerator;
use crate::features::sales::invoices::reporting::infrastructure::pdf::sales_report_pdf_generator::SalesReportPdfGenerator;
use crate::features::sales::invoices::reporting::infrastructure::persistence::adapters::postgres_sales_report_query_adapter::PostgresSalesReportQueryAdapter;

pub fn query_gateway() -> PostgresSalesReportQueryAdapter {
    PostgresSalesReportQueryAdapter::new()
}

pub fn sales_report_pdf_generator() -> SalesReportPdfGenerator {
    SalesReportPdfGenerator::new()
}

pub fn invoice_pdf_generator() -> InvoicePdfGenerator {
    InvoicePdfGenerator::new()
}

pub fn sales_report_excel_generator() -> SalesReportExcelGenerator {
    SalesReportExcelGenerator::new()
}
