use laravel::numeric::Decimal;
use uuid::Uuid;

use super::line_support::{current_year, zero};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::entity::Payment;
use crate::features::portal::application::domain::repository::*;

pub struct CreatePaymentInput {
    pub status: String,
    pub amount: Decimal,
    pub payment_method_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub payment_date: Option<String>,
    pub notes: Option<String>,
    pub target_invoice_id: Option<Uuid>,
    pub voucher_path: Option<String>,
}

pub async fn create_payment<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    input: CreatePaymentInput,
) -> Result<Payment, PortalError> {
    if input.amount <= zero() {
        return Err(PortalError::Validation(
            "Amount must be greater than zero".into(),
        ));
    }
    if input.payment_method_id.is_none() {
        return Err(PortalError::Validation(
            "Payment method cannot be null when source is PAYMENT_METHOD".into(),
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
    let payment = Payment {
        id: Uuid::new_v4(),
        payment_number: format!("PAY-{year}-{sequence:04}"),
        customer_id,
        amount: input.amount,
        payment_method_id: input.payment_method_id,
        payment_method_name: None,
        source: "PAYMENT_METHOD".into(),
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
