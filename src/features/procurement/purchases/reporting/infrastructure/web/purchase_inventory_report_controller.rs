use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::{PurchaseInventoryGroupBy, PurchaseInventoryReportFilter};
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_excel::services::generate_purchase_inventory_report_excel_use_case_impl::GeneratePurchaseInventoryReportExcelUseCaseImpl;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_excel::use_case::generate_purchase_inventory_report_excel_use_case::GeneratePurchaseInventoryReportExcelUseCase;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_pdf::services::generate_purchase_inventory_report_pdf_use_case_impl::GeneratePurchaseInventoryReportPdfUseCaseImpl;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_pdf::use_case::generate_purchase_inventory_report_pdf_use_case::GeneratePurchaseInventoryReportPdfUseCase;
use crate::features::procurement::purchases::reporting::infrastructure::config::purchase_inventory_report_config;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PurchaseInventoryReportQuery {
    pub warehouse_id: Option<String>,
    pub category_id: Option<String>,
    pub search: Option<String>,
    pub group_by: Option<String>,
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

fn parse_uuid_list(raw: Option<String>) -> laravel::Result<Vec<Uuid>> {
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
                PurchaseError::Validation(format!("Invalid id: {trimmed}")),
            )
        })?;
        result.push(id);
    }
    Ok(result)
}

fn parse_group_by(raw: Option<String>) -> laravel::Result<PurchaseInventoryGroupBy> {
    match raw.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(PurchaseInventoryGroupBy::Warehouse),
        Some(value) => PurchaseInventoryGroupBy::parse(value).ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                PurchaseError::Validation(format!(
                    "Invalid value '{value}' for parameter 'groupBy'. Expected 'warehouse' or 'product'."
                )),
            )
        }),
    }
}

fn build_filter(query: PurchaseInventoryReportQuery) -> laravel::Result<PurchaseInventoryReportFilter> {
    let warehouse_ids = parse_uuid_list(query.warehouse_id)?;
    let category_ids = parse_uuid_list(query.category_id)?;
    let group_by = parse_group_by(query.group_by)?;
    Ok(PurchaseInventoryReportFilter::new(
        warehouse_ids,
        category_ids,
        query.search,
    )
    .with_group_by(group_by))
}

pub async fn pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<PurchaseInventoryReportQuery>,
) -> laravel::Result<Download> {
    let filter = build_filter(query)?;
    let use_case = GeneratePurchaseInventoryReportPdfUseCaseImpl::new(
        purchase_inventory_report_config::query_gateway(),
        purchase_inventory_report_config::pdf_generator(),
    );
    let bytes = use_case.execute(filter).await.map_err(to_http)?;
    let today = laravel::time::today().to_string();
    let filename = crate::shared::infrastructure::report::messages::file_name(
        "shared.reports.files.purchaseInventoryReport",
        Some(&today),
        "pdf",
    );
    Ok(Download::new(filename, bytes).content_type("application/pdf"))
}

pub async fn excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<PurchaseInventoryReportQuery>,
) -> laravel::Result<Download> {
    let filter = build_filter(query)?;
    let use_case = GeneratePurchaseInventoryReportExcelUseCaseImpl::new(
        purchase_inventory_report_config::query_gateway(),
        purchase_inventory_report_config::excel_generator(),
    );
    let bytes = use_case.execute(filter).await.map_err(to_http)?;
    let today = laravel::time::today().to_string();
    let filename = crate::shared::infrastructure::report::messages::file_name(
        "shared.reports.files.purchaseInventoryReport",
        Some(&today),
        "xlsx",
    );
    Ok(Download::new(filename, bytes)
        .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/purchases/inventory/pdf", pdf);
    route.get("/reports/purchases/inventory/excel", excel);
}
