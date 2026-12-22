use std::collections::HashMap;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_result_response::PaymentResultResponse;
use crate::features::finance::treasury::payments::collection::application::services::payment_split_service::{persist_payment_splits, resolve_finance_payment_splits};
use crate::features::finance::treasury::payments::collection::application::pay_customer_debt::request::pay_customer_debt_request::PayCustomerDebtRequest;
use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use crate::features::finance::treasury::payments::collection::domain::entity::payment_allocation::PaymentAllocation;
use crate::features::finance::treasury::payments::collection::domain::entity::payment_target::PaymentTarget;
use crate::features::finance::treasury::payments::collection::domain::services::payment_allocation_service::PaymentAllocationService;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::invoice_remaining_balance::InvoiceRemainingBalance;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_number::PaymentNumber;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_allocation_repository_adapter::PaymentAllocationRepositoryAdapter;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_target_repository_adapter::PaymentTargetRepositoryAdapter;
use crate::features::finance::treasury::shared::payment_voucher::resolve_payment_voucher;

pub async fn load_remaining_balances(
    repository: &PaymentRepositoryAdapter,
    customer_id: Uuid,
) -> FinanceResult<(Vec<InvoiceRemainingBalance>, HashMap<Uuid, Decimal>)> {
    let unpaid = repository
        .find_unpaid_with_allocated_by_customer_id(customer_id)
        .await?;
    let mut allocated_by_invoice = HashMap::with_capacity(unpaid.len());
    let mut remaining = Vec::with_capacity(unpaid.len());
    for (invoice, allocated) in unpaid {
        allocated_by_invoice.insert(invoice.id, allocated.clone());
        let remaining_amount = invoice.total - allocated;
        if remaining_amount > Decimal::from(0) {
            remaining.push(InvoiceRemainingBalance::new(invoice.id, remaining_amount));
        }
    }
    Ok((remaining, allocated_by_invoice))
}

#[allow(clippy::too_many_arguments)]
pub async fn apply_planned_payment(
    repository: &PaymentRepositoryAdapter,
    allocations: &PaymentAllocationRepositoryAdapter,
    paid_by_invoice: &mut HashMap<Uuid, Decimal>,
    balances: &[InvoiceRemainingBalance],
    amount: Decimal,
    mut balance_used: Decimal,
    payment_method_id: Option<Uuid>,
    reference_number: Option<String>,
    payment_date: String,
    customer_id: Uuid,
    user_id: Uuid,
    user_name: &str,
    notes: String,
    voucher_path: Option<String>,
    payment_splits: Option<Vec<crate::features::portal::application::dto::request::PaymentSplitRequest>>,
    legacy_justificante: &Option<laravel::http::UploadedFile>,
    split_justificantes: &Option<Vec<laravel::http::UploadedFile>>,
) -> FinanceResult<Decimal> {
    if amount <= Decimal::from(0) {
        return Ok(Decimal::from(0));
    }
    let has_splits = payment_splits.as_ref().is_some_and(|items| !items.is_empty());
    let split_resolution = if has_splits {
        Some(
            resolve_finance_payment_splits(
                customer_id,
                amount.clone(),
                payment_splits.clone(),
                None,
                None,
                voucher_path.clone(),
                legacy_justificante,
                split_justificantes,
            )
            .await?,
        )
    } else {
        None
    };
    let mut payment_method_id = payment_method_id;
    let mut reference_number = reference_number;
    if let Some(resolution) = &split_resolution {
        balance_used = resolution.balance_amount.clone();
        payment_method_id = resolution.payment_method_id;
        reference_number = resolution.reference_number.clone();
    }
    if balance_used < Decimal::from(0) || balance_used > amount {
        return Err(FinanceError::Validation(
            "Balance amount must be between zero and the payment amount".into(),
        ));
    }
    let cash_amount = amount.clone() - balance_used.clone();
    if cash_amount > Decimal::from(0) && payment_method_id.is_none() {
        return Err(FinanceError::Validation(
            "Payment method is required when payment amount is greater than zero".into(),
        ));
    }
    let plans = PaymentAllocationService::plan_oldest_first(balances, amount.clone());
    if plans.is_empty() {
        return Ok(Decimal::from(0));
    }
    let total: Decimal = plans
        .iter()
        .map(|plan| plan.amount.clone())
        .fold(Decimal::from(0), |acc, value| acc + value);
    if total != amount {
        return Err(FinanceError::Conflict(
            "Payment could not be fully allocated to invoices".into(),
        ));
    }
    let first_invoice_id = plans[0].invoice_id;
    if balance_used > Decimal::from(0) {
        repository
            .consume_customer_balance(
                customer_id,
                balance_used.clone(),
                Some(first_invoice_id),
                Some(notes.clone()),
                Some(user_id),
            )
            .await?;
    }
    let (year, next_sequence, now) = repository.planning_context().await?;
    let source = if cash_amount > Decimal::from(0) {
        PaymentSource::PaymentMethod
    } else {
        PaymentSource::CustomerBalance
    };
    let method_id = if cash_amount > Decimal::from(0) {
        payment_method_id
    } else {
        None
    };
    let mut payment = Payment::create(
        PaymentNumber::of(year, next_sequence).value(),
        customer_id,
        total.clone(),
        balance_used,
        method_id,
        source,
        reference_number,
        payment_date,
        Some(notes),
        Some(user_id),
        Some(user_name.to_owned()),
        PaymentStatus::Applied,
        Some(first_invoice_id),
        split_resolution
            .as_ref()
            .and_then(|resolution| resolution.voucher_path.clone())
            .or(voucher_path),
        now.clone(),
    )?;
    payment.apply(total.clone(), now.clone())?;
    let payment_id = payment.id;
    let allocation_rows = plans
        .iter()
        .map(|plan| PaymentAllocation::create(payment_id, plan.invoice_id, plan.amount.clone(), now.clone()))
        .collect::<FinanceResult<Vec<_>>>()?;
    let target_rows = plans
        .iter()
        .map(|plan| PaymentTarget::create(payment_id, plan.invoice_id, plan.amount.clone(), now.clone()))
        .collect::<FinanceResult<Vec<_>>>()?;
    for plan in &plans {
        *paid_by_invoice
            .entry(plan.invoice_id)
            .or_insert_with(|| Decimal::from(0)) += plan.amount.clone();
    }
    repository.insert_many(std::slice::from_ref(&payment)).await?;
    if let Some(resolution) = &split_resolution {
        if let Err(error) = persist_payment_splits(payment_id, resolution).await {
            let _ = repository.delete_by_id(payment_id).await;
            return Err(error);
        }
    }
    allocations.insert_many(&allocation_rows).await?;
    if let Err(error) = PaymentTargetRepositoryAdapter::new().insert_many(&target_rows).await {
        let _ = repository.delete_by_id(payment_id).await;
        return Err(error);
    }
    Ok(total)
}

pub async fn update_invoice_statuses(
    repository: &PaymentRepositoryAdapter,
    _remaining: &[InvoiceRemainingBalance],
    _allocated_by_invoice: &HashMap<Uuid, Decimal>,
    paid_by_invoice: &HashMap<Uuid, Decimal>,
) -> FinanceResult<()> {
    let invoice_ids: Vec<Uuid> = paid_by_invoice.keys().copied().collect();
    repository.recalculate_statuses(&invoice_ids).await
}

pub struct PayAllCustomerDebtUseCase;

impl PayAllCustomerDebtUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        request: PayCustomerDebtRequest,
        user_id: Uuid,
        user_name: &str,
    ) -> FinanceResult<PaymentResultResponse> {
        let repository = PaymentRepositoryAdapter::new();
        let allocations = PaymentAllocationRepositoryAdapter::new();
        let (remaining_balances, allocated_by_invoice) = load_remaining_balances(&repository, customer_id).await?;
        if remaining_balances.is_empty() {
            return Err(FinanceError::Validation(format!(
                "Customer has no unpaid invoices: {customer_id}"
            )));
        }
        let total_amount: Decimal = remaining_balances
            .iter()
            .map(|balance| balance.remaining_amount.clone())
            .fold(Decimal::from(0), |acc, value| acc + value);
        let amount = match request.amount.clone() {
            Some(value) => {
                if value <= Decimal::from(0) {
                    return Err(FinanceError::Validation(
                        "Payment amount must be greater than zero".into(),
                    ));
                }
                if value > total_amount {
                    return Err(FinanceError::Validation(
                        "Payment amount exceeds customer's outstanding debt".into(),
                    ));
                }
                value
            }
            None => total_amount.clone(),
        };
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
        let payment_date = request
            .payment_date
            .clone()
            .ok_or_else(|| FinanceError::Validation("Payment date is required".into()))?;
        let has_splits = request.payment_splits.as_ref().is_some_and(|items| !items.is_empty());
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
        let has_splits = request.payment_splits.as_ref().is_some_and(|items| !items.is_empty());
        let default_notes = if amount == total_amount {
            "Pago total de deuda del cliente"
        } else {
            "Pago parcial de deuda del cliente"
        };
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
            custom_notes.unwrap_or_else(|| default_notes.to_owned()),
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
            message: "Pago total registrado exitosamente".to_owned(),
            requires_validation: true,
        })
    }
}
