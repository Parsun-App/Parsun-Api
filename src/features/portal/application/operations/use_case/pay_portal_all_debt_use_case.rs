use laravel::http::Request;
use uuid::Uuid;

use super::line_support::zero;
use super::payment_request_parser::{PaymentUploads, resolve_payment_request};
use super::payment_support::{CreatePaymentInput, CreatePaymentTarget, create_payment_with_targets, resolve_payment_splits};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::debt_payment_plan_service::DebtPaymentPlanService;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::{PayPortalDebtRequest, PayPortalDebtUpload};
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
        self.execute_with_voucher(customer_id, request, None).await
    }

    pub async fn execute_request(
        &self,
        customer_id: Uuid,
        request: &Request,
    ) -> Result<Vec<PaymentResponse>, PortalError> {
        let (payload, uploads) =
            resolve_payment_request::<PayPortalDebtRequest, PayPortalDebtUpload>(request).await?;
        self.execute_with_uploads(customer_id, payload, uploads).await
    }

    pub async fn execute_with_voucher(
        &self,
        customer_id: Uuid,
        request: PayPortalDebtRequest,
        voucher_path: Option<String>,
    ) -> Result<Vec<PaymentResponse>, PortalError> {
        let uploads = PaymentUploads {
            legacy_voucher: voucher_path,
            split_vouchers: Vec::new(),
        };
        self.execute_with_uploads(customer_id, request, uploads).await
    }

    pub async fn execute_with_uploads(
        &self,
        customer_id: Uuid,
        request: PayPortalDebtRequest,
        uploads: PaymentUploads,
    ) -> Result<Vec<PaymentResponse>, PortalError> {
        let balances = self.repository.unpaid_invoice_balances(customer_id).await?;
        let outstanding = DebtPaymentPlanService::outstanding(&balances);
        if outstanding <= zero() {
            return Err(PortalError::Validation("Customer has no outstanding debt".into()));
        }
        let payment_date = request
            .payment_date
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("Payment date is required".into()))?
            .to_owned();
        let splits = resolve_payment_splits(
            &self.repository,
            customer_id,
            outstanding.clone(),
            request.payment_splits,
            request.payment_method_id,
            request.reference_number.clone(),
            request.use_balance,
            request.balance_amount,
            &uploads,
        )
        .await?;
        let balance_used = splits
            .iter()
            .filter(|split| split.source == "CUSTOMER_BALANCE")
            .map(|split| split.amount.clone())
            .fold(zero(), |acc, value| acc + value);
        let plan = DebtPaymentPlanService::plan(&balances, outstanding.clone())?;
        let customer_name = self.repository.customer_name(customer_id).await?;
        let targets = plan
            .into_iter()
            .map(|(invoice_id, amount)| CreatePaymentTarget { invoice_id, amount })
            .collect::<Vec<_>>();
        let payment = create_payment_with_targets(
            &self.repository,
            customer_id,
            CreatePaymentInput {
                status: "PENDING".into(),
                amount: outstanding,
                balance_amount: balance_used,
                payment_method_id: request.payment_method_id,
                reference_number: request.reference_number,
                payment_date: Some(payment_date),
                notes: Some("Pago total de deuda".into()),
                target_invoice_id: None,
                target_order_id: None,
                voucher_path: uploads.legacy_voucher.clone(),
                splits,
                allow_no_target: false,
                is_advance: false,
            },
            &targets,
        )
        .await?;
        let (kind, title, message) = NotificationService::payment_pending();
        let detail = format!("{message}: {customer_name}");
        NotificationService::notify_admins(kind, title, &detail, "PAYMENT", payment.id).await?;
        let splits = self.repository.find_payment_splits(payment.id).await?;
        Ok(vec![PaymentResponseMapper::to_response_with_splits(&payment, &splits)])
    }
}
