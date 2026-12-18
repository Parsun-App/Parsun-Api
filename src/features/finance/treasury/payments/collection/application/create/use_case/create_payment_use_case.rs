use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::create::request::create_payment_request::CreatePaymentRequest;
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_response::PaymentResponse;
use crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentMapper;
use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_number::PaymentNumber;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::utils::{current_timestamp, current_year, require_positive_amount};

pub struct CreatePaymentUseCase;

impl CreatePaymentUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        request: CreatePaymentRequest,
        authenticated_user_id: Uuid,
    ) -> FinanceResult<PaymentResponse> {
        let repository = PaymentRepositoryAdapter::new();
        let customer_id = request
            .customer_id
            .ok_or_else(|| FinanceError::Validation("Customer is required".into()))?;
        if !repository.customer_exists(customer_id).await? {
            return Err(FinanceError::Validation(format!("Customer not found: {customer_id}")));
        }
        let target_invoice_id = request
            .target_invoice_id
            .ok_or_else(|| FinanceError::Validation("Target invoice is required".into()))?;
        let invoice = repository
            .invoice_snapshot(target_invoice_id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Invoice not found: {target_invoice_id}")))?;
        if invoice.customer_id != customer_id {
            return Err(FinanceError::Validation(format!(
                "Invoice does not belong to customer: {customer_id}"
            )));
        }
        let user_name = repository
            .find_actor_name(authenticated_user_id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("User not found: {authenticated_user_id}")))?;
        let status_value = request
            .status
            .ok_or_else(|| FinanceError::Validation("Payment status is required".into()))?;
        let status = PaymentStatus::parse(&status_value)
            .ok_or_else(|| FinanceError::Validation(format!("Invalid payment status: {status_value}")))?;
        let amount = require_positive_amount(request.amount, "Amount")?;
        if status == PaymentStatus::Refund {
            let refundable = repository.get_refundable_amount(customer_id).await?;
            if refundable <= Decimal::from(0) {
                return Err(FinanceError::Validation(
                    "Cannot create a refund because the customer has no applied payments".into(),
                ));
            }
            if amount > refundable {
                return Err(FinanceError::Validation(
                    "Refund amount cannot exceed customer's refundable balance".into(),
                ));
            }
        }
        let payment_date = request
            .payment_date
            .ok_or_else(|| FinanceError::Validation("Payment date is required".into()))?;
        let year = current_year().await?;
        let sequence = repository.get_next_sequence_for_year(year).await?;
        let payment_number = PaymentNumber::of(year, sequence).value();
        let now = current_timestamp().await?;
        let payment = Payment::create(
            payment_number,
            customer_id,
            amount,
            request.payment_method_id,
            PaymentSource::PaymentMethod,
            request.reference_number,
            payment_date,
            request.notes,
            Some(authenticated_user_id),
            Some(user_name),
            status,
            Some(target_invoice_id),
            request.voucher_path,
            now,
        )?;
        let saved = repository.save(&payment).await?;
        Ok(PaymentMapper::to_response(&saved))
    }
}
