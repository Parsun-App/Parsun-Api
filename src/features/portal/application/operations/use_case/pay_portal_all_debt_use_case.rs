use uuid::Uuid;

use super::line_support::zero;
use super::payment_support::{CreatePaymentInput, create_payment};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::debt_payment_plan_service::DebtPaymentPlanService;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::PayPortalDebtRequest;
use crate::features::portal::application::dto::response::PaymentResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;

pub struct PayPortalAllDebtUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> PayPortalAllDebtUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        request: PayPortalDebtRequest,
    ) -> Result<Vec<PaymentResponse>, PortalError> {
        let balances = self.repository.unpaid_invoice_balances(customer_id).await?;
        let outstanding = DebtPaymentPlanService::outstanding(&balances);
        if outstanding <= zero() {
            return Err(PortalError::Validation("Customer has no outstanding debt".into()));
        }
        let plan = DebtPaymentPlanService::plan(&balances, outstanding)?;
        let customer_name = self.repository.customer_name(customer_id).await?;
        let mut responses = Vec::new();
        for (invoice_id, amount) in plan {
            let payment = create_payment(
                &self.repository,
                customer_id,
                CreatePaymentInput {
                    status: "PENDING".into(),
                    amount,
                    payment_method_id: request.payment_method_id,
                    reference_number: request.reference_number.clone(),
                    payment_date: request.payment_date.clone(),
                    notes: Some("Pago total de deuda".into()),
                    target_invoice_id: Some(invoice_id),
                    voucher_path: None,
                },
            )
            .await?;
            let (kind, title, message) = NotificationService::payment_pending();
            let detail = format!("{message}: {customer_name}");
            NotificationService::notify_admins(kind, title, &detail, "PAYMENT", payment.id).await?;
            responses.push(PaymentResponseMapper::to_response(&payment));
        }
        Ok(responses)
    }
}
