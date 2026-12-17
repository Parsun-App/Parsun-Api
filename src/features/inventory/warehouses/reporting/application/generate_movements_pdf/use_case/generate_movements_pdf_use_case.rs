use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use crate::features::inventory::warehouses::reporting::application::ports::out::movements_pdf_port::MovementsPdfPort;
use crate::features::inventory::warehouses::reporting::application::ports::out::movements_report_repository_port::MovementsReportRepositoryPort;

pub struct GenerateMovementsPdfUseCase<R: MovementsReportRepositoryPort, P: MovementsPdfPort> {
    repository: R,
    pdf: P,
}

impl<R: MovementsReportRepositoryPort, P: MovementsPdfPort> GenerateMovementsPdfUseCase<R, P> {
    pub fn new(repository: R, pdf: P) -> Self {
        Self { repository, pdf }
    }

    pub async fn execute(&self, query: MovementsPdfQuery) -> Result<Vec<u8>, ReportError> {
        let items = self.repository.find_all_for_pdf(&query).await?;
        Ok(self.pdf.generate_pdf(&items))
    }
}
