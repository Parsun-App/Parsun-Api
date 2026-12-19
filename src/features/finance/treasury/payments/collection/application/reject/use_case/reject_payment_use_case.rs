use uuid::Uuid;

use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_response::PaymentResponse;
use crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentMapper;
use crate::features::finance::treasury::payments::collection::application::reject::request::reject_payment_request::RejectPaymentRequest;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::utils::current_timestamp;

pub struct RejectPaymentUseCase;

impl RejectPaymentUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: RejectPaymentRequest,
        user_id: Uuid,
        user_name: &str,
    ) -> FinanceResult<PaymentResponse> {
        let repository = PaymentRepositoryAdapter::new();
        let mut payment = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Payment not found: {id}")))?;
        let reason = request.reason.unwrap_or_default();
        let now = current_timestamp().await?;
        payment.reject(&reason, user_id, user_name, now)?;
        let saved = repository.save(&payment).await?;
        NotificationService::notify_customer(
            saved.customer_id,
            "PAYMENT_REJECTED",
            "PAYMENT",
            saved.id,
            vec![reason],
        )
        .await?;
        Ok(PaymentMapper::to_response(&saved))
    }
}
