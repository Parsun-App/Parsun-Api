use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payments::reporting::infrastructure::pdf::payment_history_report_pdf_generator::PaymentHistoryReportPdfGenerator;

pub struct GeneratePaymentHistoryReportPdfUseCase;

impl GeneratePaymentHistoryReportPdfUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        customer_id: Option<Uuid>,
        type_filter: Option<String>,
        method: Option<String>,
    ) -> FinanceResult<Vec<u8>> {
        PaymentHistoryReportPdfGenerator::generate(date_from, date_to, customer_id, type_filter, method).await
    }
}
