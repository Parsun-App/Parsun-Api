use std::collections::HashMap;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_result_response::PaymentResultResponse;
use crate::features::finance::treasury::payments::collection::application::pay_customer_debt::request::pay_customer_debt_request::PayCustomerDebtRequest;
use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use crate::features::finance::treasury::payments::collection::domain::entity::payment_allocation::PaymentAllocation;
use crate::features::finance::treasury::payments::collection::domain::services::payment_allocation_service::PaymentAllocationService;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::invoice_remaining_balance::InvoiceRemainingBalance;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_number::PaymentNumber;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_allocation_repository_adapter::PaymentAllocationRepositoryAdapter;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::utils::{current_timestamp, current_year};

pub async fn load_remaining_balances(
    repository: &PaymentRepositoryAdapter,
    allocations: &PaymentAllocationRepositoryAdapter,
    customer_id: Uuid,
) -> FinanceResult<(Vec<InvoiceRemainingBalance>, HashMap<Uuid, Decimal>)> {
    let unpaid = repository.find_unpaid_by_customer_id(customer_id).await?;
    let ids: Vec<Uuid> = unpaid.iter().map(|invoice| invoice.id).collect();
    let mut allocated_by_invoice = HashMap::new();
    for (id, amount) in allocations.sum_by_invoice_ids(&ids).await? {
        allocated_by_invoice.insert(id, amount);
    }
    let remaining = unpaid
        .into_iter()
        .map(|invoice| {
            let allocated = allocated_by_invoice
                .get(&invoice.id)
                .cloned()
                .unwrap_or_else(|| Decimal::from(0));
            InvoiceRemainingBalance::new(invoice.id, invoice.total - allocated)
        })
        .filter(|balance| balance.remaining_amount > Decimal::from(0))
        .collect();
    Ok((remaining, allocated_by_invoice))
}

pub fn subtract_balances(balances: &[InvoiceRemainingBalance], amount: Decimal) -> Vec<InvoiceRemainingBalance> {
    let mut remaining = Vec::new();
    let mut left = amount;
    for balance in balances {
        if left <= Decimal::from(0) {
            remaining.push(balance.clone());
            continue;
        }
        let used = if left < balance.remaining_amount {
            left.clone()
        } else {
            balance.remaining_amount.clone()
        };
        left = left - used.clone();
        let new_remaining = balance.remaining_amount.clone() - used;
        if new_remaining > Decimal::from(0) {
            remaining.push(InvoiceRemainingBalance::new(balance.invoice_id, new_remaining));
        }
    }
    remaining
}

#[allow(clippy::too_many_arguments)]
pub async fn apply_planned_payments(
    repository: &PaymentRepositoryAdapter,
    allocations: &PaymentAllocationRepositoryAdapter,
    paid_by_invoice: &mut HashMap<Uuid, Decimal>,
    balances: &[InvoiceRemainingBalance],
    amount: Decimal,
    payment_method_id: Option<Uuid>,
    reference_number: Option<String>,
    payment_date: String,
    customer_id: Uuid,
    user_id: Uuid,
    user_name: &str,
    source: PaymentSource,
    notes: String,
) -> FinanceResult<Decimal> {
    if amount <= Decimal::from(0) {
        return Ok(Decimal::from(0));
    }
    let year = current_year().await?;
    let mut next_sequence = repository.get_next_sequence_for_year(year).await?;
    let mut allocated = Decimal::from(0);
    for plan in PaymentAllocationService::plan_oldest_first(balances, amount) {
        let now = current_timestamp().await?;
        let method_id = if source == PaymentSource::CustomerBalance {
            None
        } else {
            payment_method_id
        };
        let mut payment = Payment::create(
            PaymentNumber::of(year, next_sequence).value(),
            customer_id,
            plan.amount.clone(),
            method_id,
            source,
            reference_number.clone(),
            payment_date.clone(),
            Some(notes.clone()),
            Some(user_id),
            Some(user_name.to_owned()),
            PaymentStatus::Applied,
            Some(plan.invoice_id),
            None,
            now.clone(),
        )?;
        next_sequence += 1;
        payment.apply(plan.amount.clone(), now.clone())?;
        let saved = repository.save(&payment).await?;
        let allocation = PaymentAllocation::create(saved.id, plan.invoice_id, plan.amount.clone(), now)?;
        allocations.save(&allocation).await?;
        *paid_by_invoice
            .entry(plan.invoice_id)
            .or_insert_with(|| Decimal::from(0)) += plan.amount.clone();
        allocated = allocated + plan.amount;
    }
    Ok(allocated)
}

pub async fn update_invoice_statuses(
    repository: &PaymentRepositoryAdapter,
    remaining: &[InvoiceRemainingBalance],
    allocated_by_invoice: &HashMap<Uuid, Decimal>,
    paid_by_invoice: &HashMap<Uuid, Decimal>,
) -> FinanceResult<()> {
    let mut totals = HashMap::new();
    for balance in remaining {
        let previous = allocated_by_invoice
            .get(&balance.invoice_id)
            .cloned()
            .unwrap_or_else(|| Decimal::from(0));
        totals.insert(balance.invoice_id, balance.remaining_amount.clone() + previous);
    }
    let mut by_status: HashMap<String, Vec<Uuid>> = HashMap::new();
    for (invoice_id, paid_entry) in paid_by_invoice {
        let total = totals.get(invoice_id).cloned().unwrap_or_else(|| Decimal::from(0));
        let paid = allocated_by_invoice
            .get(invoice_id)
            .cloned()
            .unwrap_or_else(|| Decimal::from(0))
            + paid_entry.clone();
        let status = if paid >= total {
            "PAID"
        } else if paid > Decimal::from(0) {
            "PARTIALLY_PAID"
        } else {
            "PENDING_PAYMENT"
        };
        by_status.entry(status.to_owned()).or_default().push(*invoice_id);
    }
    for (status, ids) in by_status {
        repository.update_statuses(&ids, &status).await?;
    }
    Ok(())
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
        let (remaining_balances, allocated_by_invoice) =
            load_remaining_balances(&repository, &allocations, customer_id).await?;
        if remaining_balances.is_empty() {
            return Err(FinanceError::Validation(format!(
                "Customer has no unpaid invoices: {customer_id}"
            )));
        }
        let total_amount: Decimal = remaining_balances
            .iter()
            .map(|balance| balance.remaining_amount.clone())
            .fold(Decimal::from(0), |acc, value| acc + value);
        let balance_used = if request.use_balance == Some(true) {
            request.balance_amount.clone().unwrap_or_else(|| Decimal::from(0))
        } else {
            Decimal::from(0)
        };
        if balance_used > total_amount {
            return Err(FinanceError::Validation(
                "Balance amount cannot exceed customer's outstanding debt".into(),
            ));
        }
        let payment_amount = total_amount.clone() - balance_used.clone();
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
        let payment_date = request
            .payment_date
            .ok_or_else(|| FinanceError::Validation("Payment date is required".into()))?;
        if balance_used > Decimal::from(0) {
            repository
                .consume_customer_balance(
                    customer_id,
                    balance_used.clone(),
                    None,
                    Some("Pago total de deuda".to_owned()),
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
            "Pago total de deuda del cliente".to_owned(),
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
            "Pago con saldo a favor - Pago total de deuda".to_owned(),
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
            message: "Pago total registrado exitosamente".to_owned(),
            requires_validation: true,
        })
    }
}
