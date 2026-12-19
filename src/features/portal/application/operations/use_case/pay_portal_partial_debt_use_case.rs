use laravel::http::Request;
use uuid::Uuid;

use super::line_support::zero;
use super::payment_request_parser::resolve_payment_request;
use super::payment_support::{CreatePaymentInput, CreatePaymentTarget, create_payment_with_targets, resolve_balance_used};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::debt_payment_plan_service::DebtPaymentPlanService;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::{PayPortalPartialDebtRequest, PayPortalPartialDebtUpload};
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
        self.execute_with_voucher(customer_id, request, None).await
    }

    pub async fn execute_request(
        &self,
        customer_id: Uuid,
        request: &Request,
    ) -> Result<Vec<PaymentResponse>, PortalError> {
        let (payload, voucher_path) =
            resolve_payment_request::<PayPortalPartialDebtRequest, PayPortalPartialDebtUpload>(request).await?;
        self.execute_with_voucher(customer_id, payload, voucher_path).await
    }

    pub async fn execute_with_voucher(
        &self,
        customer_id: Uuid,
        request: PayPortalPartialDebtRequest,
        voucher_path: Option<String>,
    ) -> Result<Vec<PaymentResponse>, PortalError> {
        let amount = request
            .amount
            .ok_or_else(|| PortalError::Validation("Payment amount must be greater than zero".into()))?;
        if amount <= zero() {
            return Err(PortalError::Validation(
                "Payment amount must be greater than zero".into(),
            ));
        }
        let payment_date = request
            .payment_date
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("Payment date is required".into()))?
            .to_owned();
        let balances = self.repository.unpaid_invoice_balances(customer_id).await?;
        let plan = DebtPaymentPlanService::plan(&balances, amount.clone())?;
        let balance_used = resolve_balance_used(
            &self.repository,
            customer_id,
            amount.clone(),
            request.use_balance,
            request.balance_amount,
        )
        .await?;
        let cash_total = amount.clone() - balance_used.clone();
        if cash_total > zero() && request.payment_method_id.is_none() {
            return Err(PortalError::Validation(
                "Payment method is required when payment amount is greater than zero".into(),
            ));
        }
        let customer_name = self.repository.customer_name(customer_id).await?;
        let targets = plan
            .into_iter()
            .map(|(invoice_id, allocated)| CreatePaymentTarget {
                invoice_id,
                amount: allocated,
            })
            .collect::<Vec<_>>();
        let payment = create_payment_with_targets(
            &self.repository,
            customer_id,
            CreatePaymentInput {
                status: "PENDING".into(),
                amount,
                balance_amount: balance_used,
                payment_method_id: request.payment_method_id,
                reference_number: request.reference_number,
                payment_date: Some(payment_date),
                notes: None,
                target_invoice_id: None,
                voucher_path,
            },
            &targets,
        )
        .await?;
        let (kind, title, message) = NotificationService::payment_pending();
        let detail = format!("{message}: {customer_name}");
        NotificationService::notify_admins(kind, title, &detail, "PAYMENT", payment.id).await?;
        Ok(vec![PaymentResponseMapper::to_response(&payment)])
    }
}
