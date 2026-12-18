use std::collections::HashMap;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_result_response::PaymentResultResponse;
use crate::features::finance::treasury::payments::collection::application::pay_customer_debt::use_case::pay_all_customer_debt_use_case::{
    apply_planned_payments, load_remaining_balances, subtract_balances, update_invoice_statuses,
};
use crate::features::finance::treasury::payments::collection::application::pay_partial_debt::request::pay_partial_debt_request::PayPartialDebtRequest;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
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
        let payment_amount = amount.clone() - balance_used.clone();
        if payment_amount <= Decimal::from(0) && balance_used <= Decimal::from(0) {
            return Err(FinanceError::Validation(
                "Payment amount must be greater than zero".into(),
            ));
        }
        if payment_amount > Decimal::from(0) && request.payment_method_id.is_none() {
            return Err(FinanceError::Validation(
                "Payment method is required when payment amount is greater than zero".into(),
            ));
        }
        let (remaining_balances, allocated_by_invoice) =
            load_remaining_balances(&repository, customer_id).await?;
        if remaining_balances.is_empty() {
            return Err(FinanceError::Validation(format!(
                "Customer has no unpaid invoices: {customer_id}"
            )));
        }
        let total_remaining: Decimal = remaining_balances
            .iter()
            .map(|balance| balance.remaining_amount.clone())
            .fold(Decimal::from(0), |acc, value| acc + value);
        if payment_amount > total_remaining {
            return Err(FinanceError::Validation(
                "Payment amount exceeds customer's outstanding debt".into(),
            ));
        }
        let payment_date = request
            .payment_date
            .clone()
            .ok_or_else(|| FinanceError::Validation("Payment date is required".into()))?;
        let voucher_path = resolve_payment_voucher(
            request.reference_number.as_deref(),
            &request.justificante,
            None,
        )
        .await?;
        let custom_notes = request
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if balance_used > Decimal::from(0) {
            repository
                .consume_customer_balance(
                    customer_id,
                    balance_used.clone(),
                    None,
                    Some("Pago parcial de deuda".to_owned()),
                    Some(user_id),
                )
                .await?;
        }
        let mut paid_by_invoice = HashMap::new();
        let cash_allocated = apply_planned_payments(
            &repository,
            &allocations,
            &mut paid_by_invoice,
            &remaining_balances,
            payment_amount.clone(),
            request.payment_method_id,
            request.reference_number.clone(),
            payment_date.clone(),
            customer_id,
            user_id,
            user_name,
            PaymentSource::PaymentMethod,
            custom_notes
                .clone()
                .unwrap_or_else(|| "Pago parcial de deuda del cliente".to_owned()),
            voucher_path.clone(),
        )
        .await?;
        let remaining_after_cash = subtract_balances(&remaining_balances, payment_amount.clone());
        let balance_allocated = apply_planned_payments(
            &repository,
            &allocations,
            &mut paid_by_invoice,
            &remaining_after_cash,
            balance_used.clone(),
            None,
            request.reference_number,
            payment_date,
            customer_id,
            user_id,
            user_name,
            PaymentSource::CustomerBalance,
            custom_notes
                .unwrap_or_else(|| "Pago con saldo a favor - Pago parcial de deuda".to_owned()),
            voucher_path,
        )
        .await?;
        if cash_allocated != payment_amount || balance_allocated != balance_used {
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
