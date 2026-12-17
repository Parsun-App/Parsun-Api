use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use crate::features::inventory::warehouses::reporting::application::ports::out::movements_excel_port::MovementsExcelPort;
use crate::features::inventory::warehouses::reporting::application::ports::out::movements_report_repository_port::MovementsReportRepositoryPort;

pub struct GenerateMovementsExcelUseCase<R: MovementsReportRepositoryPort, P: MovementsExcelPort> {
    repository: R,
    excel: P,
}

impl<R: MovementsReportRepositoryPort, P: MovementsExcelPort> GenerateMovementsExcelUseCase<R, P> {
    pub fn new(repository: R, excel: P) -> Self {
        Self { repository, excel }
    }

    pub async fn execute(&self, query: MovementsPdfQuery) -> Result<Vec<u8>, ReportError> {
        let items = self.repository.find_all_for_pdf(&query).await?;
        Ok(self.excel.generate_excel(&items))
    }
}
