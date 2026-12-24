use crate::features::partners::customers::balance::reporting::application::ReportError;
use crate::features::partners::customers::balance::reporting::application::dto::query::balance_movement_report_query::BalanceMovementReportQuery;
use crate::features::partners::customers::balance::reporting::application::ports::out::balance_movement_report_excel_port::BalanceMovementReportExcelPort;
use crate::features::partners::customers::balance::reporting::application::ports::out::balance_movement_report_repository_port::BalanceMovementReportRepositoryPort;

pub struct GenerateBalanceMovementsExcelUseCase<
    R: BalanceMovementReportRepositoryPort,
    E: BalanceMovementReportExcelPort,
> {
    repository: R,
    excel: E,
}

impl<R: BalanceMovementReportRepositoryPort, E: BalanceMovementReportExcelPort>
    GenerateBalanceMovementsExcelUseCase<R, E>
{
    pub fn new(repository: R, excel: E) -> Self {
        Self { repository, excel }
    }

    pub async fn execute(&self, query: BalanceMovementReportQuery) -> Result<Vec<u8>, ReportError> {
        let items = self.repository.find_all(&query).await?;
        Ok(self.excel.generate_excel(&items))
    }
}
