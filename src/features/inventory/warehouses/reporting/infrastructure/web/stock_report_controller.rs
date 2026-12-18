use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::inventory::warehouses::reporting::application::generate_stock_excel::use_case::generate_stock_excel_use_case::GenerateStockExcelUseCase;
use crate::features::inventory::warehouses::reporting::application::generate_stock_pdf::use_case::generate_stock_pdf_use_case::GenerateStockPdfUseCase;
use crate::features::inventory::warehouses::reporting::infrastructure::excel::stock_excel_generator::StockExcelGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::pdf::stock_pdf_generator::StockPdfGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::adapters::stock_report_repository_adapter::StockReportRepositoryAdapter;
use crate::features::inventory::warehouses::reporting::infrastructure::web::report_http::to_http;
use crate::features::inventory::warehouses::reporting::infrastructure::web::stock_report_query::StockReportQueryParams;
use crate::shared::infrastructure::security::JwtUser;

pub async fn get_stock_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<StockReportQueryParams>,
) -> laravel::Result<Download> {
    let query = params.to_query().map_err(to_http)?;
    let use_case = GenerateStockPdfUseCase::new(StockReportRepositoryAdapter::new(), StockPdfGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name("shared.reports.files.stockReport", None, "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn get_stock_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<StockReportQueryParams>,
) -> laravel::Result<Download> {
    let query = params.to_query().map_err(to_http)?;
    let use_case = GenerateStockExcelUseCase::new(StockReportRepositoryAdapter::new(), StockExcelGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name("shared.reports.files.stockReport", None, "xlsx"),
        bytes,
    )
    .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/inventory/stock/pdf", get_stock_pdf);
    route.get("/reports/inventory/stock/excel", get_stock_excel);
}
