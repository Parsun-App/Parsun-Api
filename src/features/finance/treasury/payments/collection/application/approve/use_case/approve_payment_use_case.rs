use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::portal::application::domain::services::notification_service::NotificationService;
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
        let mut allocations = Vec::with_capacity(targets.len().max(1));
        let order_id = if targets.is_empty() && payment.target_invoice_id.is_none() {
            repository.order_id_for_payment(payment.id).await?
        } else {
            None
        };
        if targets.is_empty() && payment.target_invoice_id.is_none() && order_id.is_none() {
            use crate::features::partners::customers::balance::application::advance::use_case::create_customer_advance_use_case::CreateCustomerAdvanceUseCase;
            use crate::features::partners::customers::balance::infrastructure::persistence::adapters::customer_balance_repository_adapter::CustomerBalanceRepositoryAdapter;
            CreateCustomerAdvanceUseCase::new(CustomerBalanceRepositoryAdapter::new())
                .execute(
                    payment.customer_id,
                    payment.amount.clone(),
                    payment.payment_method_id,
                    Some(payment.payment_number.clone()),
                    user_id,
                )
                .await
                .map_err(|error| FinanceError::Infrastructure(error.to_string()))?;
            let amount = payment.amount.clone();
            payment.apply(amount, now)?;
            let saved = repository.save(&payment).await?;
            NotificationService::notify_customer(
                saved.customer_id,
                "PAYMENT_APPROVED",
                "PAYMENT",
                saved.id,
                Vec::new(),
            )
            .await?;
            return Ok(PaymentMapper::to_response(&saved));
        }
        if targets.is_empty() && payment.target_invoice_id.is_none() && order_id.is_some() {
            if payment.balance_amount > Decimal::from(0) {
                repository
                    .consume_customer_balance(
                        payment.customer_id,
                        payment.balance_amount.clone(),
                        None,
                        Some(payment.payment_number.clone()),
                        Some(user_id),
                    )
                    .await?;
            }
            let amount = payment.amount.clone();
            payment.apply(amount, now)?;
            let saved = repository.save(&payment).await?;
            NotificationService::notify_customer(
                saved.customer_id,
                "PAYMENT_APPROVED",
                "PAYMENT",
                saved.id,
                Vec::new(),
            )
            .await?;
            return Ok(PaymentMapper::to_response(&saved));
        }
        if targets.is_empty() {
            let target_invoice_id = payment
                .target_invoice_id
                .ok_or_else(|| FinanceError::Conflict(format!("Payment has no target invoice: {id}")))?;
            if repository.invoice_snapshot(target_invoice_id).await?.is_none() {
                return Err(FinanceError::Validation(format!(
                    "Invoice not found: {target_invoice_id}"
                )));
            }
            allocations.push(PaymentAllocation::create(
                payment.id,
                target_invoice_id,
                payment.amount.clone(),
                now.clone(),
            )?);
            invoice_ids.push(target_invoice_id);
        } else {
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
        }
        if payment.balance_amount > Decimal::from(0) {
            repository
                .consume_customer_balance(
                    payment.customer_id,
                    payment.balance_amount.clone(),
                    invoice_ids.first().copied(),
                    Some(payment.payment_number.clone()),
                    Some(user_id),
                )
                .await?;
        }
        if targets.is_empty() {
            allocations_repository.save(&allocations[0]).await?;
        } else {
            allocations_repository.insert_many(&allocations).await?;
        }
        let amount = payment.amount.clone();
        payment.apply(amount, now)?;
        repository.recalculate_statuses(&invoice_ids).await?;
        let saved = repository.save(&payment).await?;
        NotificationService::notify_customer(saved.customer_id, "PAYMENT_APPROVED", "PAYMENT", saved.id, Vec::new())
            .await?;
        Ok(PaymentMapper::to_response(&saved))
    }
}
