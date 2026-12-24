use crate::features::partners::customers::balance::reporting::application::ReportError;
use crate::features::partners::customers::balance::reporting::application::dto::query::balance_movement_report_query::BalanceMovementReportQuery;
use crate::features::partners::customers::balance::reporting::application::ports::out::balance_movement_report_pdf_port::BalanceMovementReportPdfPort;
use crate::features::partners::customers::balance::reporting::application::ports::out::balance_movement_report_repository_port::BalanceMovementReportRepositoryPort;

pub struct GenerateBalanceMovementsPdfUseCase<R: BalanceMovementReportRepositoryPort, P: BalanceMovementReportPdfPort> {
    repository: R,
    pdf: P,
}

impl<R: BalanceMovementReportRepositoryPort, P: BalanceMovementReportPdfPort> GenerateBalanceMovementsPdfUseCase<R, P> {
    pub fn new(repository: R, pdf: P) -> Self {
        Self { repository, pdf }
    }

    pub async fn execute(&self, query: BalanceMovementReportQuery) -> Result<Vec<u8>, ReportError> {
        let items = self.repository.find_all(&query).await?;
        Ok(self.pdf.generate_pdf(&items))
    }
}
