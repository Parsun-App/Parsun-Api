use laravel::http::Request;
use laravel::numeric::Decimal;
use uuid::Uuid;

use super::payment_request_parser::resolve_payment_request;
use super::payment_support::{CreatePaymentInput, create_payment};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::{RegisterPortalPaymentRequest, RegisterPortalPaymentUpload};
use crate::features::portal::application::dto::response::PaymentResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;

pub struct RegisterPortalPaymentUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> RegisterPortalPaymentUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        request: RegisterPortalPaymentRequest,
    ) -> Result<PaymentResponse, PortalError> {
        self.execute_with_voucher(customer_id, request, None).await
    }

    pub async fn execute_request(&self, customer_id: Uuid, request: &Request) -> Result<PaymentResponse, PortalError> {
        let (payload, voucher_path) =
            resolve_payment_request::<RegisterPortalPaymentRequest, RegisterPortalPaymentUpload>(request).await?;
        self.execute_with_voucher(customer_id, payload, voucher_path).await
    }

    pub async fn execute_with_voucher(
        &self,
        customer_id: Uuid,
        request: RegisterPortalPaymentRequest,
        voucher_path: Option<String>,
    ) -> Result<PaymentResponse, PortalError> {
        let has_reference = request
            .reference_number
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        if !has_reference && voucher_path.is_none() {
            return Err(PortalError::Validation(
                "Debe proporcionar una referencia o un justificante de pago".into(),
            ));
        }
        let invoice_id = request
            .invoice_id
            .ok_or_else(|| PortalError::Validation("Invoice is required".into()))?;
        let amount = request
            .amount
            .ok_or_else(|| PortalError::Validation("Amount is required".into()))?;
        let payment_method_id = request
            .payment_method_id
            .ok_or_else(|| PortalError::Validation("Payment method is required".into()))?;
        let payment_date = request
            .payment_date
            .ok_or_else(|| PortalError::Validation("Payment date is required".into()))?;
        let customer_name = self.repository.customer_name(customer_id).await?;
        let payment = create_payment(
            &self.repository,
            customer_id,
            CreatePaymentInput {
                status: "PENDING".into(),
                amount,
                balance_amount: Decimal::from(0),
                payment_method_id: Some(payment_method_id),
                reference_number: request.reference_number,
                payment_date: Some(payment_date),
                notes: request.notes,
                target_invoice_id: Some(invoice_id),
                voucher_path,
            },
        )
        .await?;
        let (kind, title, message) = NotificationService::payment_pending();
        let detail = format!("{message}: {customer_name}");
        NotificationService::notify_admins(kind, title, &detail, "PAYMENT", payment.id).await?;
        Ok(PaymentResponseMapper::to_response(&payment))
    }
}
