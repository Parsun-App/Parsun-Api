use crate::procurement::purchases::reporting::infrastructure::excel::purchase_inventory_report_excel_generator::PurchaseInventoryReportExcelGenerator;
use crate::procurement::purchases::reporting::infrastructure::pdf::purchase_inventory_report_pdf_generator::PurchaseInventoryReportPdfGenerator;
use crate::procurement::purchases::reporting::infrastructure::persistence::adapters::jdbc_purchase_inventory_report_query_adapter::JdbcPurchaseInventoryReportQueryAdapter;

pub fn query_gateway() -> JdbcPurchaseInventoryReportQueryAdapter {
    JdbcPurchaseInventoryReportQueryAdapter::new()
}

pub fn pdf_generator() -> PurchaseInventoryReportPdfGenerator {
    PurchaseInventoryReportPdfGenerator::new()
}

pub fn excel_generator() -> PurchaseInventoryReportExcelGenerator {
    PurchaseInventoryReportExcelGenerator::new()
}
