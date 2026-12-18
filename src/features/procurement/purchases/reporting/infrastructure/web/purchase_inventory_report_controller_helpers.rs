use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_excel::services::generate_purchase_inventory_report_excel_use_case_impl::GeneratePurchaseInventoryReportExcelUseCaseImpl;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_excel::use_case::generate_purchase_inventory_report_excel_use_case::GeneratePurchaseInventoryReportExcelUseCase;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_pdf::services::generate_purchase_inventory_report_pdf_use_case_impl::GeneratePurchaseInventoryReportPdfUseCaseImpl;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_pdf::use_case::generate_purchase_inventory_report_pdf_use_case::GeneratePurchaseInventoryReportPdfUseCase;
use crate::features::procurement::purchases::reporting::infrastructure::config::purchase_inventory_report_config;
use crate::features::procurement::purchases::reporting::infrastructure::web::purchase_inventory_report_query::PurchaseInventoryReportQuery;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn to_http(error: PurchaseError) -> laravel::Error {
    let status = match &error {
        PurchaseError::NotFound(_) => 404,
        PurchaseError::Validation(_) => 400,
        PurchaseError::InvalidState(_) => 409,
        PurchaseError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}
