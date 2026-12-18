use uuid::Uuid;

use super::line_support::zero;
use super::payment_support::{CreatePaymentInput, create_payment};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::debt_payment_plan_service::DebtPaymentPlanService;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::PayPortalPartialDebtRequest;
use crate::features::portal::application::dto::response::PaymentResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;

pub struct PayPortalPartialDebtUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> PayPortalPartialDebtUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        request: PayPortalPartialDebtRequest,
    ) -> Result<Vec<PaymentResponse>, PortalError> {
        let amount = request
            .amount
            .ok_or_else(|| PortalError::Validation("Payment amount must be greater than zero".into()))?;
        if amount <= zero() {
            return Err(PortalError::Validation(
                "Payment amount must be greater than zero".into(),
            ));
        }
        let balances = self.repository.unpaid_invoice_balances(customer_id).await?;
        let plan = DebtPaymentPlanService::plan(&balances, amount)?;
        let customer_name = self.repository.customer_name(customer_id).await?;
        let mut responses = Vec::new();
        for (invoice_id, allocated) in plan {
            let payment = create_payment(
                &self.repository,
                customer_id,
                CreatePaymentInput {
                    status: "PENDING".into(),
                    amount: allocated,
                    payment_method_id: request.payment_method_id,
                    reference_number: request.reference_number.clone(),
                    payment_date: request.payment_date.clone(),
                    notes: None,
                    target_invoice_id: Some(invoice_id),
                    voucher_path: None,
                },
            )
            .await?;
            let (kind, title, message) = NotificationService::payment_pending();
            NotificationService::notify_admins(kind, title, message, "PAYMENT", payment.id).await?;
            let _ = &customer_name;
            responses.push(PaymentResponseMapper::to_response(&payment));
        }
        Ok(responses)
    }
}
