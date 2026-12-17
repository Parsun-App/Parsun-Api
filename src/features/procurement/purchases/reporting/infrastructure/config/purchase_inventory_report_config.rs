use crate::features::procurement::purchases::reporting::infrastructure::excel::purchase_inventory_report_excel_generator::PurchaseInventoryReportExcelGenerator;
use crate::features::procurement::purchases::reporting::infrastructure::pdf::purchase_inventory_report_pdf_generator::PurchaseInventoryReportPdfGenerator;
use crate::features::procurement::purchases::reporting::infrastructure::persistence::adapters::postgres_purchase_inventory_report_query_adapter::PostgresPurchaseInventoryReportQueryAdapter;

pub fn query_gateway() -> PostgresPurchaseInventoryReportQueryAdapter {
    PostgresPurchaseInventoryReportQueryAdapter::new()
}

pub fn pdf_generator() -> PurchaseInventoryReportPdfGenerator {
    PurchaseInventoryReportPdfGenerator::new()
}

pub fn excel_generator() -> PurchaseInventoryReportExcelGenerator {
    PurchaseInventoryReportExcelGenerator::new()
}
