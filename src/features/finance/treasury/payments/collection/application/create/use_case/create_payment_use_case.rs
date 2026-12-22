use laravel::numeric::Decimal;
use std::collections::HashSet;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::create::request::create_payment_request::CreatePaymentRequest;
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_response::PaymentResponse;
use crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentMapper;
use crate::features::finance::treasury::payments::collection::application::services::payment_split_service::{persist_payment_splits, resolve_finance_payment_splits};
use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use crate::features::finance::treasury::payments::collection::domain::entity::payment_target::PaymentTarget;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_number::PaymentNumber;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_target_repository_adapter::PaymentTargetRepositoryAdapter;
use crate::features::finance::treasury::shared::payment_voucher::resolve_payment_voucher;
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
        let amount = require_positive_amount(request.amount, "Amount")?;
        let has_splits = request.payment_splits.as_ref().is_some_and(|items| !items.is_empty());
        let split_resolution = if has_splits {
            Some(
                resolve_finance_payment_splits(
                    customer_id,
                    amount.clone(),
                    request.payment_splits.clone(),
                    None,
                    None,
                    request.voucher_path.clone(),
                    &request.justificante,
                    &request.justificantes,
                )
                .await?,
            )
        } else {
            None
        };
        let mut balance_amount = request.balance_amount.unwrap_or_else(|| Decimal::from(0));
        if let Some(resolution) = &split_resolution {
            balance_amount = resolution.balance_amount.clone();
        }
        if balance_amount < Decimal::from(0) || balance_amount > amount {
            return Err(FinanceError::Validation(
                "Balance amount must be between zero and the payment amount".into(),
            ));
        }
        if !has_splits && balance_amount > Decimal::from(0) {
            let available = repository
                .customer_balance(customer_id)
                .await?
                .unwrap_or_else(|| Decimal::from(0));
            if balance_amount > available {
                return Err(FinanceError::Validation("Insufficient balance in favor".into()));
            }
        }
        let cash_amount = amount.clone() - balance_amount.clone();
        if !has_splits && cash_amount > Decimal::from(0) && request.payment_method_id.is_none() {
            return Err(FinanceError::Validation(
                "Payment method is required when cash amount is greater than zero".into(),
            ));
        }
        let target_requests = request.targets.unwrap_or_default();
        let mut target_plan = Vec::new();
        let target_invoice_id = if target_requests.is_empty() {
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
            target_invoice_id
        } else {
            let mut seen = HashSet::new();
            let mut total = Decimal::from(0);
            for target in target_requests {
                let invoice_id = target
                    .invoice_id
                    .ok_or_else(|| FinanceError::Validation("Target invoice is required".into()))?;
                if !seen.insert(invoice_id) {
                    return Err(FinanceError::Validation(format!(
                        "Duplicate target invoice: {invoice_id}"
                    )));
                }
                let target_amount = require_positive_amount(target.amount, "Target amount")?;
                let invoice = repository
                    .invoice_snapshot(invoice_id)
                    .await?
                    .ok_or_else(|| FinanceError::Validation(format!("Invoice not found: {invoice_id}")))?;
                if invoice.customer_id != customer_id {
                    return Err(FinanceError::Validation(format!(
                        "Invoice does not belong to customer: {customer_id}"
                    )));
                }
                total = total + target_amount.clone();
                target_plan.push((invoice_id, target_amount));
            }
            if total != amount {
                return Err(FinanceError::Validation(
                    "Target amounts must add up to the payment amount".into(),
                ));
            }
            target_plan
                .first()
                .map(|(invoice_id, _)| *invoice_id)
                .ok_or_else(|| FinanceError::Validation("At least one target invoice is required".into()))?
        };
        let user_name = repository
            .find_actor_name(authenticated_user_id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("User not found: {authenticated_user_id}")))?;
        let status_value = request
            .status
            .ok_or_else(|| FinanceError::Validation("Payment status is required".into()))?;
        let status = PaymentStatus::parse(&status_value)
            .ok_or_else(|| FinanceError::Validation(format!("Invalid payment status: {status_value}")))?;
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
            .clone()
            .ok_or_else(|| FinanceError::Validation("Payment date is required".into()))?;
        let voucher_path = if let Some(resolution) = &split_resolution {
            resolution.voucher_path.clone()
        } else {
            resolve_payment_voucher(
                request.reference_number.as_deref(),
                &request.justificante,
                request.voucher_path,
            )
            .await?
        };
        let year = current_year().await?;
        let sequence = repository.get_next_sequence_for_year(year).await?;
        let payment_number = PaymentNumber::of(year, sequence).value();
        let now = current_timestamp().await?;
        let source = if cash_amount > Decimal::from(0) {
            PaymentSource::PaymentMethod
        } else {
            PaymentSource::CustomerBalance
        };
        let method_id = if let Some(resolution) = &split_resolution {
            resolution.payment_method_id
        } else if cash_amount > Decimal::from(0) {
            request.payment_method_id
        } else {
            None
        };
        let reference_number = if let Some(resolution) = &split_resolution {
            resolution.reference_number.clone()
        } else {
            request.reference_number
        };
        let payment = Payment::create(
            payment_number,
            customer_id,
            amount,
            balance_amount,
            method_id,
            source,
            reference_number,
            payment_date,
            request.notes,
            Some(authenticated_user_id),
            Some(user_name),
            status,
            Some(target_invoice_id),
            voucher_path,
            now.clone(),
        )?;
        let saved = repository.save(&payment).await?;
        if let Some(resolution) = &split_resolution {
            if let Err(error) = persist_payment_splits(saved.id, resolution).await {
                let _ = repository.delete_by_id(saved.id).await;
                return Err(error);
            }
        }
        if !target_plan.is_empty() {
            let targets = target_plan
                .into_iter()
                .map(|(invoice_id, target_amount)| {
                    PaymentTarget::create(saved.id, invoice_id, target_amount, now.clone())
                })
                .collect::<FinanceResult<Vec<_>>>()?;
            if let Err(error) = PaymentTargetRepositoryAdapter::new().insert_many(&targets).await {
                let _ = repository.delete_by_id(saved.id).await;
                return Err(error);
            }
        }
        let splits = repository.find_splits(saved.id).await?;
        Ok(PaymentMapper::to_response_with_splits(&saved, &splits))
    }
}
