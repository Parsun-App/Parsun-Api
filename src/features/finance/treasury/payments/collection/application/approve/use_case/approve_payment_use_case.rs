use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::approve::request::approve_payment_request::ApprovePaymentRequest;
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_response::PaymentResponse;
use crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentMapper;
use crate::features::finance::treasury::payments::collection::domain::entity::payment_allocation::PaymentAllocation;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_allocation_repository_adapter::PaymentAllocationRepositoryAdapter;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_target_repository_adapter::PaymentTargetRepositoryAdapter;
use crate::features::finance::treasury::shared::utils::current_timestamp;

pub struct ApprovePaymentUseCase;

impl ApprovePaymentUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: ApprovePaymentRequest,
        user_id: Uuid,
        user_name: &str,
    ) -> FinanceResult<PaymentResponse> {
        let repository = PaymentRepositoryAdapter::new();
        let allocations_repository = PaymentAllocationRepositoryAdapter::new();
        let mut payment = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Payment not found: {id}")))?;
        let reason = request.reason.unwrap_or_default();
        let now = current_timestamp().await?;
        payment.approve(&reason, user_id, user_name, now.clone())?;
        let targets = PaymentTargetRepositoryAdapter::new()
            .find_by_payment_id(payment.id)
            .await?;
        let mut invoice_ids = Vec::new();
        if targets.is_empty() {
            let target_invoice_id = payment
                .target_invoice_id
                .ok_or_else(|| FinanceError::Conflict(format!("Payment has no target invoice: {id}")))?;
            if repository.invoice_snapshot(target_invoice_id).await?.is_none() {
                return Err(FinanceError::Validation(format!(
                    "Invoice not found: {target_invoice_id}"
                )));
            }
            let allocation = PaymentAllocation::create(
                payment.id,
                target_invoice_id,
                payment.amount.clone(),
                now.clone(),
            )?;
            allocations_repository.save(&allocation).await?;
            invoice_ids.push(target_invoice_id);
        } else {
            let mut allocations = Vec::with_capacity(targets.len());
            let mut total = Decimal::from(0);
            for target in &targets {
                if repository.invoice_snapshot(target.invoice_id).await?.is_none() {
                    return Err(FinanceError::Validation(format!(
                        "Invoice not found: {}",
                        target.invoice_id
                    )));
                }
                total = total + target.amount.clone();
                allocations.push(PaymentAllocation::create(
                    payment.id,
                    target.invoice_id,
                    target.amount.clone(),
                    now.clone(),
                )?);
                invoice_ids.push(target.invoice_id);
            }
            if total != payment.amount {
                return Err(FinanceError::Validation(
                    "Payment targets do not add up to the payment amount".into(),
                ));
            }
            allocations_repository.insert_many(&allocations).await?;
        }
        let amount = payment.amount.clone();
        payment.apply(amount, now)?;
        repository.recalculate_statuses(&invoice_ids).await?;
        let saved = repository.save(&payment).await?;
        Ok(PaymentMapper::to_response(&saved))
    }
}
