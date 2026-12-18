use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_filter::PurchaseReportFilter;
use crate::features::procurement::purchases::reporting::application::generate_purchase_pdf::services::generate_purchase_pdf_use_case_impl::GeneratePurchasePdfUseCaseImpl;
use crate::features::procurement::purchases::reporting::application::generate_purchase_pdf::use_case::generate_purchase_pdf_use_case::GeneratePurchasePdfUseCase;
use crate::features::procurement::purchases::reporting::application::generate_purchases_report_pdf::services::generate_purchases_report_pdf_use_case_impl::GeneratePurchasesReportPdfUseCaseImpl;
use crate::features::procurement::purchases::reporting::application::generate_purchases_report_pdf::use_case::generate_purchases_report_pdf_use_case::GeneratePurchasesReportPdfUseCase;
use crate::features::procurement::purchases::reporting::infrastructure::config::purchases_report_config;
use crate::shared::infrastructure::security::JwtUser;
pub use crate::features::procurement::purchases::reporting::application::dto::query::purchases_report_query::{PurchasesReportQuery};

pub(crate) fn to_http(error: PurchaseError) -> laravel::Error {
    let status = match &error {
        PurchaseError::NotFound(_) => 404,
        PurchaseError::Validation(_) => 400,
        PurchaseError::InvalidState(_) => 409,
        PurchaseError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}
