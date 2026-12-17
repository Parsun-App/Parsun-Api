use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockPdfQuery;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_excel_port::StockExcelPort;
use crate::features::inventory::warehouses::reporting::application::ports::out::stock_report_repository_port::StockReportRepositoryPort;

pub struct GenerateStockExcelUseCase<R: StockReportRepositoryPort, P: StockExcelPort> {
    repository: R,
    excel: P,
}

impl<R: StockReportRepositoryPort, P: StockExcelPort> GenerateStockExcelUseCase<R, P> {
    pub fn new(repository: R, excel: P) -> Self {
        Self { repository, excel }
    }

    pub async fn execute(&self, query: StockPdfQuery) -> Result<Vec<u8>, ReportError> {
        let items = self.repository.find_all_for_pdf(&query).await?;
        Ok(self.excel.generate_excel(&items, query.group_by))
    }
}
