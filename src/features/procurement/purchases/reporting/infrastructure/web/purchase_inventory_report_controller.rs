use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_excel::services::generate_purchase_inventory_report_excel_use_case_impl::GeneratePurchaseInventoryReportExcelUseCaseImpl;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_excel::use_case::generate_purchase_inventory_report_excel_use_case::GeneratePurchaseInventoryReportExcelUseCase;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_pdf::services::generate_purchase_inventory_report_pdf_use_case_impl::GeneratePurchaseInventoryReportPdfUseCaseImpl;
use crate::features::procurement::purchases::reporting::application::generate_inventory_report_pdf::use_case::generate_purchase_inventory_report_pdf_use_case::GeneratePurchaseInventoryReportPdfUseCase;
use crate::features::procurement::purchases::reporting::infrastructure::config::purchase_inventory_report_config;
use crate::features::procurement::purchases::reporting::infrastructure::web::purchase_inventory_report_query::PurchaseInventoryReportQuery;
use crate::shared::infrastructure::security::JwtUser;
use super::purchase_inventory_report_controller_helpers::*;

pub async fn pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<PurchaseInventoryReportQuery>,
) -> laravel::Result<Download> {
    let filter = query.to_filter().map_err(to_http)?;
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
    let filter = query.to_filter().map_err(to_http)?;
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
    Ok(
        Download::new(filename, bytes)
            .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    )
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/purchases/inventory/pdf", pdf);
    route.get("/reports/purchases/inventory/excel", excel);
}
