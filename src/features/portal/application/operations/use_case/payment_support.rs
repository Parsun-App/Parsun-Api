use std::collections::HashSet;

use laravel::numeric::Decimal;
use uuid::Uuid;

use super::line_support::{current_year, zero};
use super::payment_request_parser::PaymentUploads;
use crate::features::portal::application::domain::entity::{Payment, PaymentSplit, PaymentTarget};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::request::PaymentSplitRequest;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[derive(Debug, Clone)]
pub struct CreatePaymentTarget {
    pub invoice_id: Uuid,
    pub amount: Decimal,
}

#[derive(Debug, Clone)]
pub struct CreatePaymentSplitInput {
    pub payment_method_id: Option<Uuid>,
    pub source: String,
    pub amount: Decimal,
    pub reference_number: Option<String>,
    pub voucher_path: Option<String>,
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
    pub target_order_id: Option<Uuid>,
    pub voucher_path: Option<String>,
    pub splits: Vec<CreatePaymentSplitInput>,
    pub allow_no_target: bool,
    pub is_advance: bool,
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

pub async fn resolve_payment_splits<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    total: Decimal,
    request_splits: Option<Vec<PaymentSplitRequest>>,
    legacy_method_id: Option<Uuid>,
    legacy_reference: Option<String>,
    use_balance: Option<bool>,
    balance_amount: Option<Decimal>,
    uploads: &PaymentUploads,
) -> Result<Vec<CreatePaymentSplitInput>, PortalError> {
    let Some(request_splits) = request_splits.filter(|items| !items.is_empty()) else {
        let balance_used = resolve_balance_used(repository, customer_id, total.clone(), use_balance, balance_amount).await?;
        let cash_amount = total - balance_used.clone();
        if cash_amount > zero() && legacy_method_id.is_none() {
            return Err(PortalError::Validation(
                "Payment method is required when payment amount is greater than zero".into(),
            ));
        }
        let mut splits = Vec::new();
        if balance_used > zero() {
            splits.push(CreatePaymentSplitInput {
                payment_method_id: None,
                source: "CUSTOMER_BALANCE".into(),
                amount: balance_used,
                reference_number: None,
                voucher_path: None,
            });
        }
        if cash_amount > zero() {
            splits.push(CreatePaymentSplitInput {
                payment_method_id: legacy_method_id,
                source: "PAYMENT_METHOD".into(),
                amount: cash_amount,
                reference_number: legacy_reference,
                voucher_path: uploads.legacy_voucher.clone(),
            });
        }
        if splits.is_empty() {
            return Err(PortalError::Validation("Amount must be greater than zero".into()));
        }
        return Ok(splits);
    };

    let methods = repository.list_payment_methods().await?;
    let mut balance_total = zero();
    let mut splits_total = zero();
    let mut splits = Vec::with_capacity(request_splits.len());
    for split in request_splits {
        let amount = split
            .amount
            .ok_or_else(|| PortalError::Validation("Cada forma de pago debe indicar un monto".into()))?;
        if amount <= zero() {
            return Err(PortalError::Validation(
                "El monto de cada forma de pago debe ser mayor a cero".into(),
            ));
        }
        splits_total = splits_total + amount.clone();
        let reference = split
            .reference_number
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        if let Some(method_id) = split.payment_method_id {
            if !methods.iter().any(|method| method.id == method_id && method.active) {
                return Err(PortalError::Validation("Método de pago no válido o inactivo".into()));
            }
            let uploaded_voucher = match split.voucher_index {
                Some(index) if index >= 0 => Some(
                    uploads
                        .split_vouchers
                        .get(index as usize)
                        .cloned()
                        .ok_or_else(|| PortalError::Validation("Comprobante de pago no encontrado".into()))?,
                ),
                Some(_) => return Err(PortalError::Validation("Comprobante de pago no válido".into())),
                None => None,
            };
            let voucher_path = uploaded_voucher.or_else(|| {
                if uploads.split_vouchers.is_empty() {
                    uploads.legacy_voucher.clone()
                } else {
                    None
                }
            });
            if reference.is_none() && voucher_path.is_none() {
                return Err(PortalError::Validation(
                    "Cada forma de pago debe tener su referencia o comprobante adjunto".into(),
                ));
            }
            splits.push(CreatePaymentSplitInput {
                payment_method_id: Some(method_id),
                source: "PAYMENT_METHOD".into(),
                amount,
                reference_number: reference,
                voucher_path,
            });
        } else {
            balance_total = balance_total + amount.clone();
            splits.push(CreatePaymentSplitInput {
                payment_method_id: None,
                source: "CUSTOMER_BALANCE".into(),
                amount,
                reference_number: reference,
                voucher_path: None,
            });
        }
    }
    if splits_total != total {
        return Err(PortalError::Validation(
            "La suma de las formas de pago debe ser igual al monto total".into(),
        ));
    }
    if balance_total > zero() {
        let available = repository.customer_balance(customer_id).await?;
        if balance_total > available {
            return Err(PortalError::Validation("Saldo a favor insuficiente".into()));
        }
    }
    Ok(splits)
}

pub async fn create_payment<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    mut input: CreatePaymentInput,
) -> Result<Payment, PortalError> {
    if input.splits.is_empty() {
        let balance = input.balance_amount.clone();
        if balance < zero() || balance > input.amount {
            return Err(PortalError::Validation(
                "Balance amount must be between zero and the payment amount".into(),
            ));
        }
        let cash_amount = input.amount.clone() - balance.clone();
        if cash_amount > zero() && input.payment_method_id.is_none() {
            return Err(PortalError::Validation(
                "Payment method is required when cash amount is greater than zero".into(),
            ));
        }
        if balance > zero() {
            input.splits.push(CreatePaymentSplitInput {
                payment_method_id: None,
                source: "CUSTOMER_BALANCE".into(),
                amount: balance,
                reference_number: None,
                voucher_path: None,
            });
        }
        if cash_amount > zero() {
            input.splits.push(CreatePaymentSplitInput {
                payment_method_id: input.payment_method_id,
                source: "PAYMENT_METHOD".into(),
                amount: cash_amount,
                reference_number: input.reference_number.clone(),
                voucher_path: input.voucher_path.clone(),
            });
        }
    }
    if input.amount <= zero() {
        return Err(PortalError::Validation("Amount must be greater than zero".into()));
    }
    let split_total = input
        .splits
        .iter()
        .map(|split| split.amount.clone())
        .fold(zero(), |acc, value| acc + value);
    if split_total != input.amount {
        return Err(PortalError::Validation(
            "La suma de las formas de pago debe ser igual al monto total".into(),
        ));
    }
    let balance_total = input
        .splits
        .iter()
        .filter(|split| split.source == "CUSTOMER_BALANCE")
        .map(|split| split.amount.clone())
        .fold(zero(), |acc, value| acc + value);
    input.balance_amount = balance_total.clone();
    let cash_split = input.splits.iter().find(|split| split.source == "PAYMENT_METHOD");
    if let Some(split) = cash_split {
        if input.payment_method_id.is_none() {
            input.payment_method_id = split.payment_method_id;
        }
    }
    if input.payment_method_id.is_none() {
        input.payment_method_id = input.splits.iter().find_map(|split| split.payment_method_id);
    }
    if input.reference_number.is_none() {
        input.reference_number = input
            .splits
            .iter()
            .find_map(|split| split.reference_number.clone());
    }
    if input.voucher_path.is_none() {
        input.voucher_path = input
            .splits
            .iter()
            .find_map(|split| split.voucher_path.clone());
    }
    let payment_date = input
        .payment_date
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| PortalError::Validation("Payment date is required".into()))?;
    if input.target_invoice_id.is_none() && input.target_order_id.is_none() && !input.allow_no_target {
        return Err(PortalError::Validation(
            "Target invoice or order is required".into(),
        ));
    }
    if let Some(target_invoice_id) = input.target_invoice_id {
        let invoice = repository
            .find_invoice_by_id(target_invoice_id)
            .await?
            .ok_or_else(|| PortalError::Validation(format!("Invoice not found: {target_invoice_id}")))?;
        if invoice.customer_id != customer_id {
            return Err(PortalError::Validation(format!(
                "Invoice does not belong to customer: {customer_id}"
            )));
        }
    }
    let year = current_year();
    let sequence = repository.next_payment_number(year, &payment_date).await?;
    let source = if cash_split.is_some() {
        "PAYMENT_METHOD"
    } else {
        "CUSTOMER_BALANCE"
    };
    let payment = Payment {
        id: Uuid::new_v4(),
        payment_number: format!("PAY-{year}-{sequence:04}"),
        customer_id,
        amount: input.amount,
        balance_amount: input.balance_amount,
        payment_method_id: input.payment_method_id,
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
        target_invoice_id: input.target_invoice_id,
        target_order_id: input.target_order_id,
        is_advance: input.is_advance,
        voucher_path: input.voucher_path,
    };
    let saved = repository.insert_payment(&payment).await?;
    let split_rows: Vec<PaymentSplit> = input
        .splits
        .into_iter()
        .map(|split| PaymentSplit {
            id: Uuid::new_v4(),
            payment_id: saved.id,
            payment_method_id: split.payment_method_id,
            payment_method_name: None,
            source: split.source,
            amount: split.amount,
            reference_number: split.reference_number,
            voucher_path: split.voucher_path,
        })
        .collect();
    repository.insert_payment_splits(&split_rows).await?;
    Ok(saved)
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
