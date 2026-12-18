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

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PurchasesReportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub supplier_id: Option<Uuid>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
}

fn to_http(error: PurchaseError) -> laravel::Error {
    let status = match &error {
        PurchaseError::NotFound(_) => 404,
        PurchaseError::Validation(_) => 400,
        PurchaseError::InvalidState(_) => 409,
        PurchaseError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub async fn purchase_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = Uuid::parse_str(&id).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            PurchaseError::Validation(format!("Invalid purchase id: {id}")),
        )
    })?;
    let use_case = GeneratePurchasePdfUseCaseImpl::new(
        purchases_report_config::query_gateway(),
        purchases_report_config::purchase_pdf_generator(),
    );
    let bytes = use_case.execute(id).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.purchaseDocument",
            Some(&id.to_string()),
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<PurchasesReportQuery>,
) -> laravel::Result<Download> {
    let filter = PurchaseReportFilter {
        date_from: query.date_from,
        date_to: query.date_to,
        supplier_id: query.supplier_id,
        status: query.status,
        product_id: query.product_id,
        category_id: query.category_id,
    };
    let use_case = GeneratePurchasesReportPdfUseCaseImpl::new(
        purchases_report_config::query_gateway(),
        purchases_report_config::purchases_report_pdf_generator(),
    );
    let bytes = use_case.execute(filter).await.map_err(to_http)?;
    let today = laravel::time::today().to_string();
    let filename = crate::shared::infrastructure::report::messages::file_name(
        "shared.reports.files.purchasesReport",
        Some(&today),
        "pdf",
    );
    Ok(Download::new(filename, bytes).content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/purchases/pdf", report_pdf);
    route.get("/reports/purchases/{id}/pdf", purchase_pdf);
}
