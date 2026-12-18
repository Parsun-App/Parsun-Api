use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_response::PaymentResponse;
use crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentMapper;
use crate::features::finance::treasury::payments::collection::application::update::request::update_payment_request::UpdatePaymentRequest;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::utils::current_timestamp;

pub struct UpdatePaymentUseCase;

impl UpdatePaymentUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, id: Uuid, request: UpdatePaymentRequest) -> FinanceResult<PaymentResponse> {
        let repository = PaymentRepositoryAdapter::new();
        let payment = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Payment not found: {id}")))?;
        let reference_number = request.reference_number.or_else(|| payment.reference_number.clone());
        let payment_date = request.payment_date.unwrap_or_else(|| payment.payment_date.clone());
        let payment_method_id = request.payment_method_id.or(payment.payment_method_id);
        let notes = request.notes.or_else(|| payment.notes.clone());
        let now = current_timestamp().await?;
        let updated = payment.with_updated_details(
            reference_number,
            payment_date,
            payment_method_id,
            notes,
            now,
            payment.verified_at.clone(),
        );
        let saved = repository.save(&updated).await?;
        Ok(PaymentMapper::to_response(&saved))
    }
}
