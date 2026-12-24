use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::partners::customers::balance::reporting::application::ReportError;
use crate::features::partners::customers::balance::reporting::application::dto::query::balance_movement_report_query::BalanceMovementReportQueryParams;
use crate::features::partners::customers::balance::reporting::application::generate_balance_movements_excel::use_case::generate_balance_movements_excel_use_case::GenerateBalanceMovementsExcelUseCase;
use crate::features::partners::customers::balance::reporting::application::generate_balance_movements_pdf::use_case::generate_balance_movements_pdf_use_case::GenerateBalanceMovementsPdfUseCase;
use crate::features::partners::customers::balance::reporting::infrastructure::excel::balance_movement_report_excel_generator::BalanceMovementReportExcelGenerator;
use crate::features::partners::customers::balance::reporting::infrastructure::pdf::balance_movement_report_pdf_generator::BalanceMovementReportPdfGenerator;
use crate::features::partners::customers::balance::reporting::infrastructure::persistence::adapters::balance_movement_report_repository_adapter::BalanceMovementReportRepositoryAdapter;
use crate::shared::infrastructure::security::JwtUser;

fn to_http(error: ReportError) -> laravel::Error {
    let status = match &error {
        ReportError::Validation(_) => 400,
        ReportError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub async fn get_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<BalanceMovementReportQueryParams>,
) -> laravel::Result<Download> {
    let query = params.to_query().map_err(to_http)?;
    let use_case = GenerateBalanceMovementsPdfUseCase::new(
        BalanceMovementReportRepositoryAdapter::new(),
        BalanceMovementReportPdfGenerator::new(),
    );
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.balanceMovementsReport",
            None,
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn get_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<BalanceMovementReportQueryParams>,
) -> laravel::Result<Download> {
    let query = params.to_query().map_err(to_http)?;
    let use_case = GenerateBalanceMovementsExcelUseCase::new(
        BalanceMovementReportRepositoryAdapter::new(),
        BalanceMovementReportExcelGenerator::new(),
    );
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.balanceMovementsReport",
            None,
            "xlsx",
        ),
        bytes,
    )
    .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/customers/balance-movements/pdf", get_pdf);
    route.get("/reports/customers/balance-movements/excel", get_excel);
}
