use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockPdfQuery;
use crate::features::inventory::warehouses::reporting::application::generate_stock_excel::use_case::generate_stock_excel_use_case::GenerateStockExcelUseCase;
use crate::features::inventory::warehouses::reporting::application::generate_stock_pdf::use_case::generate_stock_pdf_use_case::GenerateStockPdfUseCase;
use crate::features::inventory::warehouses::reporting::infrastructure::excel::stock_excel_generator::StockExcelGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::pdf::stock_pdf_generator::StockPdfGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::adapters::stock_report_repository_adapter::StockReportRepositoryAdapter;
use crate::features::inventory::warehouses::reporting::infrastructure::web::catalog_report_controller::{parse_optional_uuid, to_http};
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct StockReportQueryParams {
    pub warehouse_id: Option<String>,
    pub category_id: Option<String>,
    pub with_stock: Option<bool>,
    pub low_stock: Option<bool>,
}

pub async fn get_stock_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<StockReportQueryParams>,
) -> laravel::Result<Download> {
    let query = StockPdfQuery {
        warehouse_id: parse_optional_uuid(params.warehouse_id, "warehouseId")?,
        category_id: parse_optional_uuid(params.category_id, "categoryId")?,
        with_stock: params.with_stock,
        low_stock: params.low_stock,
    };
    let use_case = GenerateStockPdfUseCase::new(StockReportRepositoryAdapter::new(), StockPdfGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new("stock-almacenes.pdf", bytes).content_type("application/pdf"))
}

pub async fn get_stock_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<StockReportQueryParams>,
) -> laravel::Result<Download> {
    let query = StockPdfQuery {
        warehouse_id: parse_optional_uuid(params.warehouse_id, "warehouseId")?,
        category_id: parse_optional_uuid(params.category_id, "categoryId")?,
        with_stock: params.with_stock,
        low_stock: params.low_stock,
    };
    let use_case = GenerateStockExcelUseCase::new(StockReportRepositoryAdapter::new(), StockExcelGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new("stock-almacenes.xlsx", bytes).content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}
