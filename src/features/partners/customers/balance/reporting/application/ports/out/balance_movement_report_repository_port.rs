use crate::features::partners::customers::balance::reporting::application::ReportError;
use crate::features::partners::customers::balance::reporting::application::dto::query::balance_movement_report_query::BalanceMovementReportQuery;
use crate::features::partners::customers::balance::reporting::application::dto::response::balance_movement_report_response::BalanceMovementReportResponse;

#[allow(async_fn_in_trait)]
pub trait BalanceMovementReportRepositoryPort {
    async fn find_all(
        &self,
        query: &BalanceMovementReportQuery,
    ) -> Result<Vec<BalanceMovementReportResponse>, ReportError>;
}
