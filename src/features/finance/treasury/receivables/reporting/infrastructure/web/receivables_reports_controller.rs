use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceError;
use crate::features::finance::treasury::receivables::reporting::application::generate_accounts_receivable_report_pdf::use_case::generate_accounts_receivable_report_pdf_use_case::GenerateAccountsReceivableReportPdfUseCase;
use crate::features::finance::treasury::receivables::reporting::application::generate_collections_report_pdf::use_case::generate_collections_report_pdf_use_case::GenerateCollectionsReportPdfUseCase;
use crate::features::finance::treasury::shared::utils::current_date;
use crate::shared::infrastructure::security::JwtUser;
pub use crate::features::finance::treasury::receivables::reporting::application::dto::query::receivables_report_queries::{AccountsReceivablePdfQuery, CollectionsPdfQuery};

pub async fn accounts_receivable_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<AccountsReceivablePdfQuery>,
) -> laravel::Result<Download> {
    let bytes = GenerateAccountsReceivableReportPdfUseCase::new()
        .execute(
            query.customer_id,
            query.overdue_only.unwrap_or(false),
            query.date_from,
            query.date_to,
        )
        .await
        .map_err(FinanceError::into_http)?;
    let today = current_date().await.map_err(FinanceError::into_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.accountsReceivableReport",
            Some(&today),
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn collections_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<CollectionsPdfQuery>,
) -> laravel::Result<Download> {
    let bytes = GenerateCollectionsReportPdfUseCase::new()
        .execute(query.customer_id, query.aging_from)
        .await
        .map_err(FinanceError::into_http)?;
    let today = current_date().await.map_err(FinanceError::into_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.collectionsReport",
            Some(&today),
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/finance/accounts-receivable/pdf", accounts_receivable_pdf);
    route.get("/reports/finance/collections/pdf", collections_pdf);
}
