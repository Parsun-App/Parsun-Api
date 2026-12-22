use std::collections::HashMap;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_result_response::PaymentResultResponse;
use crate::features::finance::treasury::payments::collection::application::pay_customer_debt::use_case::pay_all_customer_debt_use_case::{
    apply_planned_payment, load_remaining_balances, update_invoice_statuses,
};
use crate::features::finance::treasury::payments::collection::application::pay_partial_debt::request::pay_partial_debt_request::PayPartialDebtRequest;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_allocation_repository_adapter::PaymentAllocationRepositoryAdapter;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::payment_voucher::resolve_payment_voucher;
use crate::features::finance::treasury::shared::utils::require_positive_amount;

pub struct PayPartialDebtUseCase;

impl PayPartialDebtUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        request: PayPartialDebtRequest,
        user_id: Uuid,
        user_name: &str,
    ) -> FinanceResult<PaymentResultResponse> {
        let repository = PaymentRepositoryAdapter::new();
        let allocations = PaymentAllocationRepositoryAdapter::new();
        let amount = require_positive_amount(request.amount.clone(), "Amount")?;
        let balance_used = if request.use_balance == Some(true) {
            request.balance_amount.clone().unwrap_or_else(|| Decimal::from(0))
        } else {
            Decimal::from(0)
        };
        if balance_used > amount {
            return Err(FinanceError::Validation(
                "Balance amount cannot exceed payment amount".into(),
            ));
        }
        let has_splits = request.payment_splits.as_ref().is_some_and(|items| !items.is_empty());
        let cash_amount = amount.clone() - balance_used.clone();
        if !has_splits && cash_amount > Decimal::from(0) && request.payment_method_id.is_none() {
            return Err(FinanceError::Validation(
                "Payment method is required when payment amount is greater than zero".into(),
            ));
        }
        let (remaining_balances, allocated_by_invoice) = load_remaining_balances(&repository, customer_id).await?;
        if remaining_balances.is_empty() {
            return Err(FinanceError::Validation(format!(
                "Customer has no unpaid invoices: {customer_id}"
            )));
        }
        let total_remaining: Decimal = remaining_balances
            .iter()
            .map(|balance| balance.remaining_amount.clone())
            .fold(Decimal::from(0), |acc, value| acc + value);
        if amount > total_remaining {
            return Err(FinanceError::Validation(
                "Payment amount exceeds customer's outstanding debt".into(),
            ));
        }
        let payment_date = request
            .payment_date
            .clone()
            .ok_or_else(|| FinanceError::Validation("Payment date is required".into()))?;
        let voucher_path = if has_splits {
            None
        } else {
            resolve_payment_voucher(request.reference_number.as_deref(), &request.justificante, None).await?
        };
        let custom_notes = request
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let mut paid_by_invoice = HashMap::new();
        let allocated = apply_planned_payment(
            &repository,
            &allocations,
            &mut paid_by_invoice,
            &remaining_balances,
            amount.clone(),
            balance_used,
            request.payment_method_id,
            request.reference_number.clone(),
            payment_date,
            customer_id,
            user_id,
            user_name,
            custom_notes.unwrap_or_else(|| "Pago parcial de deuda del cliente".to_owned()),
            voucher_path,
            request.payment_splits.clone(),
            &request.justificante,
            &request.justificantes,
        )
        .await?;
        if allocated != amount {
            return Err(FinanceError::Conflict(
                "Payment could not be fully allocated to invoices".into(),
            ));
        }
        update_invoice_statuses(
            &repository,
            &remaining_balances,
            &allocated_by_invoice,
            &paid_by_invoice,
        )
        .await?;
        Ok(PaymentResultResponse {
            id: None,
            status: "APPLIED".to_owned(),
            message: "Pago parcial registrado exitosamente".to_owned(),
            requires_validation: true,
        })
    }
}
