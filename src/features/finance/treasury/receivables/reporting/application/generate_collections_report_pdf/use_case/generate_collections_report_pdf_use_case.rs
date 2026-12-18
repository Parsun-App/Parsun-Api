use uuid::Uuid;

use crate::features::finance::treasury::receivables::reporting::infrastructure::pdf::collections_report_pdf_generator::CollectionsReportPdfGenerator;
use crate::features::finance::treasury::shared::error::FinanceResult;

pub struct GenerateCollectionsReportPdfUseCase;

impl GenerateCollectionsReportPdfUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, customer_id: Option<Uuid>, aging_from: Option<String>) -> FinanceResult<Vec<u8>> {
        CollectionsReportPdfGenerator::generate(customer_id, aging_from).await
    }
}
