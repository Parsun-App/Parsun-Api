use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;

#[allow(async_fn_in_trait)]
pub trait MovementsReportRepositoryPort {
    async fn find_all_for_pdf(&self, query: &MovementsPdfQuery) -> Result<Vec<MovementReportResponse>, ReportError>;
}
