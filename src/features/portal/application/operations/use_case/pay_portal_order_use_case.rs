use laravel::http::Request;
use uuid::Uuid;

use super::line_support::zero;
use super::payment_request_parser::{PaymentUploads, resolve_payment_request};
use super::payment_support::{CreatePaymentInput, create_payment, resolve_payment_splits};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::dto::request::{PayPortalOrderRequest, PayPortalOrderUpload};
use crate::features::portal::application::dto::response::PaymentResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;

pub struct PayPortalOrderUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> PayPortalOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_request(
        &self,
        customer_id: Uuid,
        order_id: Uuid,
        request: &Request,
    ) -> Result<PaymentResponse, PortalError> {
        let (payload, uploads) =
            resolve_payment_request::<PayPortalOrderRequest, PayPortalOrderUpload>(request).await?;
        self.execute_with_uploads(customer_id, order_id, payload, uploads).await
    }

    pub async fn execute_with_uploads(
        &self,
        customer_id: Uuid,
        order_id: Uuid,
        request: PayPortalOrderRequest,
        uploads: PaymentUploads,
    ) -> Result<PaymentResponse, PortalError> {
        let order = self
            .repository
            .find_order_by_id(order_id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {order_id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, order.customer_id, "Order")?;
        if order.invoice_id.is_some() || matches!(order.status.as_str(), "CANCELLED" | "INVOICED") {
            return Err(PortalError::Validation(
                "No se puede adjuntar pago a un pedido facturado o cancelado".into(),
            ));
        }
        let amount = request
            .amount
            .ok_or_else(|| PortalError::Validation("Payment amount must be greater than zero".into()))?;
        if amount <= zero() {
            return Err(PortalError::Validation(
                "Payment amount must be greater than zero".into(),
            ));
        }
        let already_paid = self.repository.order_paid_amount(order_id).await?;
        let remaining = order.subtotal.clone() - already_paid;
        if amount > remaining {
            return Err(PortalError::Validation(
                "El pago no puede superar el total pendiente del pedido".into(),
            ));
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
            amount.clone(),
            request.payment_splits,
            request.payment_method_id,
            request.reference_number.clone(),
            None,
            None,
            &uploads,
        )
        .await?;
        let balance_used = splits
            .iter()
            .filter(|split| split.source == "CUSTOMER_BALANCE")
            .map(|split| split.amount.clone())
            .fold(zero(), |acc, value| acc + value);
        let customer_name = self.repository.customer_name(customer_id).await?;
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
                notes: request.notes.or_else(|| Some(format!("Pago adjunto al pedido {}", order.order_number))),
                target_invoice_id: None,
                target_order_id: Some(order_id),
                voucher_path: uploads.legacy_voucher.clone(),
                splits,
                allow_no_target: false,
                is_advance: false,
            },
        )
        .await?;
        let (kind, title, message) = NotificationService::payment_pending();
        let detail = format!("{message}: {customer_name}");
        NotificationService::notify_admins(kind, title, &detail, "PAYMENT", payment.id).await?;
        let stored_splits = self.repository.find_payment_splits(payment.id).await?;
        Ok(PaymentResponseMapper::to_response_with_splits(&payment, &stored_splits))
    }
}
