use std::collections::HashSet;

use laravel::numeric::Decimal;
use uuid::Uuid;

use super::line_support::{current_year, zero};
use crate::features::portal::application::domain::entity::{Payment, PaymentTarget};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[derive(Debug, Clone)]
pub struct CreatePaymentTarget {
    pub invoice_id: Uuid,
    pub amount: Decimal,
}

pub struct CreatePaymentInput {
    pub status: String,
    pub amount: Decimal,
    pub balance_amount: Decimal,
    pub payment_method_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub payment_date: Option<String>,
    pub notes: Option<String>,
    pub target_invoice_id: Option<Uuid>,
    pub voucher_path: Option<String>,
}

fn validate_targets(targets: &[CreatePaymentTarget]) -> Result<Decimal, PortalError> {
    if targets.is_empty() {
        return Err(PortalError::Validation(
            "At least one target invoice is required".into(),
        ));
    }
    let mut seen = HashSet::new();
    let mut total = zero();
    for target in targets {
        if !seen.insert(target.invoice_id) {
            return Err(PortalError::Validation(format!(
                "Duplicate target invoice: {}",
                target.invoice_id
            )));
        }
        if target.amount <= zero() {
            return Err(PortalError::Validation(
                "Target amount must be greater than zero".into(),
            ));
        }
        total = total + target.amount.clone();
    }
    Ok(total)
}

pub async fn create_payment<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    input: CreatePaymentInput,
) -> Result<Payment, PortalError> {
    if input.amount <= zero() {
        return Err(PortalError::Validation("Amount must be greater than zero".into()));
    }
    if input.balance_amount < zero() || input.balance_amount > input.amount {
        return Err(PortalError::Validation(
            "Balance amount must be between zero and the payment amount".into(),
        ));
    }
    let cash_amount = input.amount.clone() - input.balance_amount.clone();
    if cash_amount > zero() && input.payment_method_id.is_none() {
        return Err(PortalError::Validation(
            "Payment method is required when cash amount is greater than zero".into(),
        ));
    }
    let payment_date = input
        .payment_date
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| PortalError::Validation("Payment date is required".into()))?;
    let target_invoice_id = input
        .target_invoice_id
        .ok_or_else(|| PortalError::Validation("Target invoice is required".into()))?;
    let invoice = repository
        .find_invoice_by_id(target_invoice_id)
        .await?
        .ok_or_else(|| PortalError::Validation(format!("Invoice not found: {target_invoice_id}")))?;
    if invoice.customer_id != customer_id {
        return Err(PortalError::Validation(format!(
            "Invoice does not belong to customer: {customer_id}"
        )));
    }
    let year = current_year();
    let sequence = repository.next_payment_number(year, &payment_date).await?;
    let source = if cash_amount > zero() {
        "PAYMENT_METHOD"
    } else {
        "CUSTOMER_BALANCE"
    };
    let payment_method_id = if cash_amount > zero() {
        input.payment_method_id
    } else {
        None
    };
    let payment = Payment {
        id: Uuid::new_v4(),
        payment_number: format!("PAY-{year}-{sequence:04}"),
        customer_id,
        amount: input.amount,
        balance_amount: input.balance_amount,
        payment_method_id,
        payment_method_name: None,
        source: source.into(),
        reference_number: input.reference_number,
        payment_date,
        notes: input.notes,
        status: input.status,
        applied_amount: zero(),
        created_by: None,
        created_by_name: None,
        created_at: String::new(),
        updated_at: String::new(),
        cancelled_reason: None,
        verified_by: None,
        verified_by_name: None,
        verified_at: None,
        target_invoice_id: Some(target_invoice_id),
        voucher_path: input.voucher_path,
    };
    repository.insert_payment(&payment).await
}

pub async fn create_payment_with_targets<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    mut input: CreatePaymentInput,
    targets: &[CreatePaymentTarget],
) -> Result<Payment, PortalError> {
    let total = validate_targets(targets)?;
    if total != input.amount {
        return Err(PortalError::Validation(
            "Target amounts must add up to the payment amount".into(),
        ));
    }
    input.target_invoice_id = Some(targets[0].invoice_id);
    let payment = create_payment(repository, customer_id, input).await?;
    let rows = targets
        .iter()
        .map(|target| PaymentTarget::create(payment.id, target.invoice_id, target.amount.clone()))
        .collect::<Result<Vec<_>, _>>()?;
    repository.insert_payment_targets(&rows).await?;
    Ok(payment)
}

pub async fn resolve_balance_used<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    total: Decimal,
    use_balance: Option<bool>,
    balance_amount: Option<Decimal>,
) -> Result<Decimal, PortalError> {
    if use_balance != Some(true) {
        return Ok(zero());
    }
    let requested = balance_amount.unwrap_or_else(zero);
    if requested <= zero() {
        return Ok(zero());
    }
    if requested > total {
        return Err(PortalError::Validation(
            "Balance amount cannot exceed payment amount".into(),
        ));
    }
    let available = repository.customer_balance(customer_id).await?;
    if requested > available {
        return Err(PortalError::Validation("Insufficient balance in favor".into()));
    }
    Ok(requested)
}
