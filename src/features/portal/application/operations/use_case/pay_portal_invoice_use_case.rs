use uuid::Uuid;

use super::payment_support::{CreatePaymentInput, create_payment};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::dto::request::PayPortalInvoiceRequest;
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
        let invoice = self
            .repository
            .find_invoice_by_id(invoice_id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Invoice not found with id: {invoice_id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, invoice.customer_id, "Invoice")?;
        let amount = request
            .amount
            .ok_or_else(|| PortalError::Validation("Amount is required".into()))?;
        if amount <= crate::features::portal::application::operations::use_case::line_support::zero() {
            return Err(PortalError::Validation("Amount must be greater than zero".into()));
        }
        if request.payment_date.as_deref().map(str::trim).unwrap_or("").is_empty() {
            return Err(PortalError::Validation("Payment date is required".into()));
        }
        let payment = create_payment(
            &self.repository,
            customer_id,
            CreatePaymentInput {
                status: "PENDING".into(),
                amount: amount.clone(),
                payment_method_id: request.payment_method_id,
                reference_number: request.reference_number,
                payment_date: request.payment_date,
                notes: None,
                target_invoice_id: Some(invoice_id),
                voucher_path: None,
            },
        )
        .await?;
        let (kind, title, message) = NotificationService::payment_pending();
        NotificationService::notify_admins(kind, title, message, "PAYMENT", payment.id).await?;
        Ok(PaymentResponseMapper::to_response(&payment))
    }
}
