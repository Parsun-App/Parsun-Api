use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use crate::features::inventory::warehouses::reporting::application::generate_movements_excel::use_case::generate_movements_excel_use_case::GenerateMovementsExcelUseCase;
use crate::features::inventory::warehouses::reporting::application::generate_movements_pdf::use_case::generate_movements_pdf_use_case::GenerateMovementsPdfUseCase;
use crate::features::inventory::warehouses::reporting::infrastructure::excel::movements_excel_generator::MovementsExcelGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::pdf::movements_pdf_generator::MovementsPdfGenerator;
use crate::features::inventory::warehouses::reporting::infrastructure::persistence::adapters::movements_report_repository_adapter::MovementsReportRepositoryAdapter;
use crate::features::inventory::warehouses::reporting::infrastructure::web::report_http::{parse_optional_uuid, to_http};
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct MovementsReportQueryParams {
    pub warehouse_id: Option<String>,
    pub product_id: Option<String>,
    pub movement_type: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

pub async fn get_movements_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<MovementsReportQueryParams>,
) -> laravel::Result<Download> {
    let query = MovementsPdfQuery {
        warehouse_id: parse_optional_uuid(params.warehouse_id, "warehouseId")?,
        product_id: parse_optional_uuid(params.product_id, "productId")?,
        movement_type: params.movement_type,
        date_from: params.date_from,
        date_to: params.date_to,
    };
    let use_case =
        GenerateMovementsPdfUseCase::new(MovementsReportRepositoryAdapter::new(), MovementsPdfGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name("shared.reports.files.movementsReport", None, "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn get_movements_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(params): Query<MovementsReportQueryParams>,
) -> laravel::Result<Download> {
    let query = MovementsPdfQuery {
        warehouse_id: parse_optional_uuid(params.warehouse_id, "warehouseId")?,
        product_id: parse_optional_uuid(params.product_id, "productId")?,
        movement_type: params.movement_type,
        date_from: params.date_from,
        date_to: params.date_to,
    };
    let use_case =
        GenerateMovementsExcelUseCase::new(MovementsReportRepositoryAdapter::new(), MovementsExcelGenerator::new());
    let bytes = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.movementsReport",
            None,
            "xlsx",
        ),
        bytes,
    )
    .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/inventory/movements/pdf", get_movements_pdf);
    route.get("/reports/inventory/movements/excel", get_movements_excel);
}
