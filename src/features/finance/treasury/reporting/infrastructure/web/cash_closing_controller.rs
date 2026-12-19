use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::finance::treasury::reporting::application::dto::query::cash_closing_query::CashClosingQuery;
use crate::features::finance::treasury::reporting::application::generate_cash_closing_detail_excel::use_case::generate_cash_closing_detail_excel_use_case::GenerateCashClosingDetailExcelUseCase;
use crate::features::finance::treasury::reporting::application::generate_cash_closing_detail_pdf::use_case::generate_cash_closing_detail_pdf_use_case::GenerateCashClosingDetailPdfUseCase;
use crate::features::finance::treasury::reporting::application::generate_cash_closing_summary_excel::use_case::generate_cash_closing_summary_excel_use_case::GenerateCashClosingSummaryExcelUseCase;
use crate::features::finance::treasury::reporting::application::generate_cash_closing_summary_pdf::use_case::generate_cash_closing_summary_pdf_use_case::GenerateCashClosingSummaryPdfUseCase;
use crate::features::finance::treasury::shared::error::FinanceError;
use crate::shared::infrastructure::report::messages::file_name;
use crate::shared::infrastructure::security::JwtUser;

const XLSX_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

pub async fn detail_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<CashClosingQuery>,
) -> laravel::Result<Download> {
    let bytes = GenerateCashClosingDetailPdfUseCase::new()
        .execute(query.date)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Download::new(
        file_name("shared.reports.files.cashClosingDetailReport", None, "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn detail_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<CashClosingQuery>,
) -> laravel::Result<Download> {
    let bytes = GenerateCashClosingDetailExcelUseCase::new()
        .execute(query.date)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Download::new(
        file_name("shared.reports.files.cashClosingDetailReport", None, "xlsx"),
        bytes,
    )
    .content_type(XLSX_CONTENT_TYPE))
}

pub async fn summary_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<CashClosingQuery>,
) -> laravel::Result<Download> {
    let bytes = GenerateCashClosingSummaryPdfUseCase::new()
        .execute(query.date)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Download::new(
        file_name("shared.reports.files.cashClosingSummaryReport", None, "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn summary_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<CashClosingQuery>,
) -> laravel::Result<Download> {
    let bytes = GenerateCashClosingSummaryExcelUseCase::new()
        .execute(query.date)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Download::new(
        file_name("shared.reports.files.cashClosingSummaryReport", None, "xlsx"),
        bytes,
    )
    .content_type(XLSX_CONTENT_TYPE))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/finance/cash-closing/detail/pdf", detail_pdf);
    route.get("/reports/finance/cash-closing/detail/excel", detail_excel);
    route.get("/reports/finance/cash-closing/summary/pdf", summary_pdf);
    route.get("/reports/finance/cash-closing/summary/excel", summary_excel);
}
