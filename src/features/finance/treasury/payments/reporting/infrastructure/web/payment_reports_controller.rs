use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{parse_uuid, FinanceError};
use crate::features::finance::treasury::payments::reporting::application::generate_payment_history_report_pdf::use_case::generate_payment_history_report_pdf_use_case::GeneratePaymentHistoryReportPdfUseCase;
use crate::features::finance::treasury::payments::reporting::application::generate_payment_pdf::use_case::generate_payment_pdf_use_case::GeneratePaymentPdfUseCase;
use crate::features::finance::treasury::shared::utils::current_date;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PaymentHistoryPdfQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub type_filter: Option<String>,
    pub method: Option<String>,
}

pub async fn payment_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let bytes = GeneratePaymentPdfUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.paymentDocument",
            Some(&id.to_string()),
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn payment_history_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<PaymentHistoryPdfQuery>,
) -> laravel::Result<Download> {
    let bytes = GeneratePaymentHistoryReportPdfUseCase::new()
        .execute(
            query.date_from,
            query.date_to,
            query.customer_id,
            query.type_filter,
            query.method,
        )
        .await
        .map_err(FinanceError::into_http)?;
    let today = current_date().await.map_err(FinanceError::into_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.paymentHistoryReport",
            Some(&today),
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/finance/payments/{id}/pdf", payment_pdf);
    route.get("/reports/finance/payment-history/pdf", payment_history_pdf);
}
