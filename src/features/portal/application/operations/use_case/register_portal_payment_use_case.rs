use laravel::http::Request;
use uuid::Uuid;

use super::payment_request_parser::{PaymentUploads, resolve_payment_request};
use super::payment_support::{CreatePaymentInput, create_payment, resolve_payment_splits};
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
        let (payload, uploads) =
            resolve_payment_request::<RegisterPortalPaymentRequest, RegisterPortalPaymentUpload>(request).await?;
        self.execute_with_uploads(customer_id, payload, uploads).await
    }

    pub async fn execute_advance_request(
        &self,
        customer_id: Uuid,
        request: &Request,
    ) -> Result<PaymentResponse, PortalError> {
        let (payload, uploads) =
            resolve_payment_request::<RegisterPortalPaymentRequest, RegisterPortalPaymentUpload>(request).await?;
        self.execute_with_uploads_mode(customer_id, payload, uploads, true).await
    }

    pub async fn execute_with_voucher(
        &self,
        customer_id: Uuid,
        request: RegisterPortalPaymentRequest,
        voucher_path: Option<String>,
    ) -> Result<PaymentResponse, PortalError> {
        let uploads = PaymentUploads {
            legacy_voucher: voucher_path,
            split_vouchers: Vec::new(),
        };
        self.execute_with_uploads_mode(customer_id, request, uploads, false).await
    }

    pub async fn execute_with_uploads(
        &self,
        customer_id: Uuid,
        request: RegisterPortalPaymentRequest,
        uploads: PaymentUploads,
    ) -> Result<PaymentResponse, PortalError> {
        self.execute_with_uploads_mode(customer_id, request, uploads, false).await
    }

    async fn execute_with_uploads_mode(
        &self,
        customer_id: Uuid,
        request: RegisterPortalPaymentRequest,
        uploads: PaymentUploads,
        is_advance: bool,
    ) -> Result<PaymentResponse, PortalError> {
        let has_reference = request
            .reference_number
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        let has_splits = request
            .payment_splits
            .as_ref()
            .is_some_and(|splits| !splits.is_empty());
        if !is_advance && !has_splits && !has_reference && uploads.legacy_voucher.is_none() {
            return Err(PortalError::Validation(
                "Debe proporcionar una referencia o un justificante de pago".into(),
            ));
        }
        let invoice_id = if is_advance {
            None
        } else {
            Some(
                request
                    .invoice_id
                    .ok_or_else(|| PortalError::Validation("Invoice is required".into()))?,
            )
        };
        let amount = request
            .amount
            .ok_or_else(|| PortalError::Validation("Amount is required".into()))?;
        let payment_method_id = request.payment_method_id;
        let payment_date = request
            .payment_date
            .ok_or_else(|| PortalError::Validation("Payment date is required".into()))?;
        let customer_name = self.repository.customer_name(customer_id).await?;
        let splits = resolve_payment_splits(
            &self.repository,
            customer_id,
            amount.clone(),
            request.payment_splits,
            payment_method_id,
            request.reference_number.clone(),
            None,
            None,
            &uploads,
        )
        .await?;
        if is_advance && splits.iter().any(|split| split.source == "CUSTOMER_BALANCE") {
            return Err(PortalError::Validation(
                "No se puede usar saldo a favor para generar un anticipo".into(),
            ));
        }
        let payment = create_payment(
            &self.repository,
            customer_id,
            CreatePaymentInput {
                status: "PENDING".into(),
                amount,
                balance_amount: crate::features::portal::application::operations::use_case::line_support::zero(),
                payment_method_id,
                reference_number: request.reference_number,
                payment_date: Some(payment_date),
                notes: request.notes.or_else(|| {
                    if is_advance {
                        Some("Anticipo / saldo a favor".into())
                    } else {
                        None
                    }
                }),
                target_invoice_id: invoice_id,
                target_order_id: None,
                voucher_path: uploads.legacy_voucher.clone(),
                splits,
                allow_no_target: is_advance,
                is_advance,
            },
        )
        .await?;
        let (kind, title, message) = if is_advance {
            NotificationService::advance_pending()
        } else {
            NotificationService::payment_pending()
        };
        let detail = format!("{message}: {customer_name}");
        NotificationService::notify_admins(kind, title, &detail, "PAYMENT", payment.id).await?;
        let stored_splits = self.repository.find_payment_splits(payment.id).await?;
        Ok(PaymentResponseMapper::to_response_with_splits(&payment, &stored_splits))
    }
}
