use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::queries::use_case::get_payment_by_id_use_case::GetPaymentByIdUseCase;
use crate::features::finance::treasury::payments::reporting::application::dto::model::payment_report_data::PaymentReportData;
use crate::features::finance::treasury::payments::reporting::infrastructure::pdf::payment_pdf_generator::PaymentPdfGenerator;

pub struct GeneratePaymentPdfUseCase;

impl GeneratePaymentPdfUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, payment_id: Uuid) -> FinanceResult<Vec<u8>> {
        let payment = GetPaymentByIdUseCase::new()
            .execute(payment_id)
            .await
            .map_err(|error| match error {
                FinanceError::Validation(message) => FinanceError::NotFound(message),
                other => other,
            })?;
        let data = PaymentReportData {
            id: payment.id,
            payment_number: payment.payment_number,
            amount: payment.amount,
            reference_number: payment.reference_number,
            notes: payment.notes,
            status: payment.status,
            created_at: payment.created_at,
        };
        Ok(PaymentPdfGenerator::generate_payment_pdf(&data))
    }
}
