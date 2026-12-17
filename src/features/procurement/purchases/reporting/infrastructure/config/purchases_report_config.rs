use crate::features::procurement::purchases::application::queries::services::purchase_document_query_service::PurchaseDocumentQueryService;
use crate::features::procurement::purchases::infrastructure::persistence::adapters::purchase_repository_adapter::PurchaseRepositoryAdapter;
use crate::features::procurement::purchases::reporting::infrastructure::integration::purchase_document_query_adapter::PurchaseDocumentQueryAdapter;
use crate::features::procurement::purchases::reporting::infrastructure::pdf::purchase_pdf_generator::PurchasePdfGenerator;
use crate::features::procurement::purchases::reporting::infrastructure::pdf::purchases_report_pdf_generator::PurchasesReportPdfGenerator;

pub fn query_gateway() -> PurchaseDocumentQueryAdapter<PurchaseDocumentQueryService<PurchaseRepositoryAdapter>> {
    PurchaseDocumentQueryAdapter::new(PurchaseDocumentQueryService::new(PurchaseRepositoryAdapter::new()))
}

pub fn purchase_pdf_generator() -> PurchasePdfGenerator {
    PurchasePdfGenerator::new()
}

pub fn purchases_report_pdf_generator() -> PurchasesReportPdfGenerator {
    PurchasesReportPdfGenerator::new()
}
