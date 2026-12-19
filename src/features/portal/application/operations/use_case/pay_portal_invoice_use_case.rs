use laravel::http::Request;
use uuid::Uuid;

use super::line_support::zero;
use super::payment_request_parser::resolve_payment_request;
use super::payment_support::{CreatePaymentInput, create_payment, resolve_balance_used};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::dto::request::{PayPortalInvoiceRequest, PayPortalInvoiceUpload};
use crate::features::portal::application::dto::response::PaymentResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;

pub struct PayPortalInvoiceUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> PayPortalInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        invoice_id: Uuid,
        request: PayPortalInvoiceRequest,
    ) -> Result<PaymentResponse, PortalError> {
        self.execute_with_voucher(customer_id, invoice_id, request, None).await
    }

    pub async fn execute_request(
        &self,
        customer_id: Uuid,
        invoice_id: Uuid,
        request: &Request,
    ) -> Result<PaymentResponse, PortalError> {
        let (payload, voucher_path) =
            resolve_payment_request::<PayPortalInvoiceRequest, PayPortalInvoiceUpload>(request).await?;
        self.execute_with_voucher(customer_id, invoice_id, payload, voucher_path)
            .await
    }

    pub async fn execute_with_voucher(
        &self,
        customer_id: Uuid,
        invoice_id: Uuid,
        request: PayPortalInvoiceRequest,
        voucher_path: Option<String>,
    ) -> Result<PaymentResponse, PortalError> {
        let invoice = self
            .repository
            .find_invoice_by_id(invoice_id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Invoice not found with id: {invoice_id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, invoice.customer_id, "Invoice")?;
        let amount = request
            .amount
            .ok_or_else(|| PortalError::Validation("Amount is required".into()))?;
        if amount <= zero() {
            return Err(PortalError::Validation("Amount must be greater than zero".into()));
        }
        let payment_date = request
            .payment_date
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("Payment date is required".into()))?
            .to_owned();
        let balance_used = resolve_balance_used(
            &self.repository,
            customer_id,
            amount.clone(),
            request.use_balance,
            request.balance_amount,
        )
        .await?;
        let cash_amount = amount.clone() - balance_used.clone();
        if cash_amount > zero() && request.payment_method_id.is_none() {
            return Err(PortalError::Validation(
                "Payment method is required when payment amount is greater than zero".into(),
            ));
        }

        let payment = create_payment(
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
                target_invoice_id: Some(invoice_id),
                voucher_path,
            },
        )
        .await?;
        let (kind, title, message) = NotificationService::payment_pending();
        NotificationService::notify_admins(kind, title, message, "PAYMENT", payment.id).await?;
        Ok(PaymentResponseMapper::to_response(&payment))
    }
}
