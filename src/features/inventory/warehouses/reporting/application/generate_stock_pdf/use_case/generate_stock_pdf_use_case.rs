use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockPdfQuery;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_pdf_port::StockPdfPort;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_report_repository_port::StockReportRepositoryPort;

pub struct GenerateStockPdfUseCase<R: StockReportRepositoryPort, P: StockPdfPort> {
    repository: R,
    pdf: P,
}

impl<R: StockReportRepositoryPort, P: StockPdfPort> GenerateStockPdfUseCase<R, P> {
    pub fn new(repository: R, pdf: P) -> Self {
        Self { repository, pdf }
    }

    pub async fn execute(&self, query: StockPdfQuery) -> Result<Vec<u8>, ReportError> {
        let items = self.repository.find_all_for_pdf(&query).await?;
        Ok(self.pdf.generate_pdf(&items, query.group_by))
    }
}
