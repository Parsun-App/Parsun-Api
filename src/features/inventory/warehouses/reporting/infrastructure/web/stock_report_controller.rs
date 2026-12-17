use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::{StockGroupBy, StockPdfQuery};
use crate::features::inventory::warehouses::reporting::application::generate_stock_excel::use_case::generate_stock_excel_use_case::GenerateStockExcelUseCase;
use crate::features::inventory::warehouses::reporting::application::generate_stock_pdf::use_case::generate_stock_pdf_use_case::GenerateStockPdfUseCase;
use crate::features::inventory::warehouses::reporting::infrastructure::excel::stock_excel_generator::StockExcelGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::pdf::stock_pdf_generator::StockPdfGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::adapters::stock_report_repository_adapter::StockReportRepositoryAdapter;
use crate::features::inventory::warehouses::reporting::infrastructure::web::report_http::to_http;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct StockReportQueryParams {
    pub warehouse_id: Option<String>,
    pub category_id: Option<String>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
    pub group_by: Option<String>,
}

fn parse_uuid_list(raw: Option<String>, parameter: &str) -> laravel::Result<Vec<Uuid>> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    let mut result = Vec::new();
    for value in raw.split(',') {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id = Uuid::parse_str(trimmed).map_err(|_| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                ReportError::Validation(format!(
                    "Invalid value '{trimmed}' for parameter '{parameter}'. Expected a valid UUID."
                )),
            )
        })?;
        result.push(id);
    }
    Ok(result)
}

fn parse_group_by(raw: Option<String>) -> laravel::Result<StockGroupBy> {
    match raw.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(StockGroupBy::Warehouse),
        Some(value) => StockGroupBy::parse(value).ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                ReportError::Validation(format!(
                    "Invalid value '{value}' for parameter 'groupBy'. Expected 'warehouse' or 'product'."
                )),
            )
        }),
    }
}

fn build_query(params: StockReportQueryParams) -> laravel::Result<StockPdfQuery> {
    Ok(StockPdfQuery {
        warehouse_ids: parse_uuid_list(params.warehouse_id, "warehouseId")?,
        category_ids: parse_uuid_list(params.category_id, "categoryId")?,
        with_stock: params.with_stock,
        low_stock: params.low_stock,
        group_by: parse_group_by(params.group_by)?,
    })
}

pub async fn get_stock_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<StockReportQueryParams>,
) -> laravel::Result<Download> {
    let query = build_query(params)?;
    let use_case = GenerateStockPdfUseCase::new(StockReportRepositoryAdapter::new(), StockPdfGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.stockReport", None, "pdf"), bytes).content_type("application/pdf"))
}

pub async fn get_stock_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<StockReportQueryParams>,
) -> laravel::Result<Download> {
    let query = build_query(params)?;
    let use_case = GenerateStockExcelUseCase::new(StockReportRepositoryAdapter::new(), StockExcelGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.stockReport", None, "xlsx"), bytes).content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/inventory/stock/pdf", get_stock_pdf);
    route.get("/reports/inventory/stock/excel", get_stock_excel);
}
