use crate::features::finance::treasury::reporting::application::services::report_date::resolve_report_date;
use crate::features::finance::treasury::reporting::infrastructure::pdf::detail_pdf_generator::CashClosingDetailPdfGenerator;
use crate::features::finance::treasury::reporting::infrastructure::persistence::adapters::cash_closing_query_adapter::CashClosingQueryAdapter;
use crate::features::finance::treasury::shared::error::FinanceResult;

pub struct GenerateCashClosingDetailPdfUseCase;

impl GenerateCashClosingDetailPdfUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, date: Option<String>) -> FinanceResult<Vec<u8>> {
        let date = resolve_report_date(date).await?;
        let data = CashClosingQueryAdapter::new().load(&date).await?;
        Ok(CashClosingDetailPdfGenerator::generate(&data))
    }
}
