use laravel::auth::Authenticated;
use laravel::http::{Download, Json};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::{CatalogGroupBy, CatalogPdfQuery};
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use crate::features::inventory::warehouses::reporting::application::generate_catalog_excel::use_case::generate_catalog_excel_use_case::GenerateCatalogExcelUseCase;
use crate::features::inventory::warehouses::reporting::application::generate_catalog_pdf::use_case::generate_catalog_pdf_use_case::GenerateCatalogPdfUseCase;
use crate::features::inventory::warehouses::reporting::application::get_catalog_report::use_case::get_catalog_report_use_case::GetCatalogReportUseCase;
use crate::features::inventory::warehouses::reporting::infrastructure::excel::catalog_excel_generator::CatalogExcelGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::pdf::catalog_pdf_generator::CatalogPdfGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::adapters::catalog_report_repository_adapter::CatalogReportRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct CatalogReportQueryParams {
    pub search: Option<String>,
    pub category_id: Option<String>,
    pub category_ids: Option<Vec<String>>,
    pub warehouse_id: Option<String>,
    pub warehouse_ids: Option<Vec<String>>,
    pub composite: Option<bool>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
    pub group_by: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

pub(crate) fn to_http(error: ReportError) -> laravel::Error {
    let status = match &error {
        ReportError::Validation(_) => 400,
        ReportError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_optional_uuid(raw: Option<String>, parameter: &str) -> laravel::Result<Option<Uuid>> {
    match raw {
        Some(value) if !value.trim().is_empty() => Uuid::parse_str(value.trim()).map(Some).map_err(|_| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                ReportError::Validation(format!(
                    "Invalid value '{value}' for parameter '{parameter}'. Expected a valid UUID."
                )),
            )
        }),
        _ => Ok(None),
    }
}

fn parse_group_by(raw: Option<String>) -> laravel::Result<CatalogGroupBy> {
    match raw.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(CatalogGroupBy::Warehouse),
        Some(value) => CatalogGroupBy::parse(value).ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                ReportError::Validation(format!(
                    "Invalid value '{value}' for parameter 'groupBy'. Expected 'warehouse' or 'product'."
                )),
            )
        }),
    }
}

fn uuid_list(
    singular: Option<String>,
    multiple: Option<Vec<String>>,
    parameter: &str,
) -> laravel::Result<Vec<Uuid>> {
    let mut values = Vec::new();
    if let Some(value) = parse_optional_uuid(singular, parameter)? {
        values.push(value);
    }
    for raw in multiple.unwrap_or_default() {
        if let Some(value) = parse_optional_uuid(Some(raw), parameter)? {
            if !values.contains(&value) {
                values.push(value);
            }
        }
    }
    Ok(values)
}

pub async fn get_catalog(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<CatalogReportQueryParams>,
) -> laravel::Result<Json<PageResponse<CatalogReportResponse>>> {
    let category_ids = uuid_list(params.category_id, params.category_ids, "categoryId")?;
    let warehouse_ids = uuid_list(params.warehouse_id, params.warehouse_ids, "warehouseId")?;
    let page = params.page.unwrap_or(0);
    let size = params.size.unwrap_or(20);
    if page < 0 {
        return Err(crate::shared::infrastructure::i18n::http_error(400, ReportError::Validation("Page must be zero or greater".into())));
    }
    if size <= 0 {
        return Err(crate::shared::infrastructure::i18n::http_error(400, ReportError::Validation("Size must be greater than zero".into())));
    }
    let query = CatalogReportQuery {
        search: params.search,
        category_ids,
        warehouse_ids,
        composite: params.composite,
        with_stock: params.with_stock,
        low_stock: params.low_stock,
        page,
        size,
    };
    let use_case = GetCatalogReportUseCase::new(CatalogReportRepositoryAdapter::new());
    let response = use_case.execute(query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_catalog_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<CatalogReportQueryParams>,
) -> laravel::Result<Download> {
    let query = CatalogPdfQuery {
        search: params.search.clone(),
        category_ids: uuid_list(params.category_id.clone(), params.category_ids.clone(), "categoryId")?,
        warehouse_ids: uuid_list(params.warehouse_id.clone(), params.warehouse_ids.clone(), "warehouseId")?,
        composite: params.composite,
        with_stock: params.with_stock,
        low_stock: params.low_stock,
        group_by: parse_group_by(params.group_by.clone())?,
    };
    let use_case = GenerateCatalogPdfUseCase::new(CatalogReportRepositoryAdapter::new(), CatalogPdfGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new("reporte-productos.pdf", bytes).content_type("application/pdf"))
}

pub async fn get_catalog_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<CatalogReportQueryParams>,
) -> laravel::Result<Download> {
    let query = CatalogPdfQuery {
        search: params.search,
        category_ids: uuid_list(params.category_id, params.category_ids, "categoryId")?,
        warehouse_ids: uuid_list(params.warehouse_id, params.warehouse_ids, "warehouseId")?,
        composite: params.composite,
        with_stock: params.with_stock,
        low_stock: params.low_stock,
        group_by: parse_group_by(params.group_by)?,
    };
    let use_case = GenerateCatalogExcelUseCase::new(CatalogReportRepositoryAdapter::new(), CatalogExcelGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new("reporte-productos.xlsx", bytes)
        .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}
