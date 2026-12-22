use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::application::pay_invoice::request::pay_invoice_request::PayInvoiceRequest;
use crate::features::finance::treasury::payments::collection::application::pay_invoice::use_case::pay_invoice_use_case::PayInvoiceUseCase;
use crate::features::portal::application::dto::request::PaymentSplitRequest;

fn decimal_from_f64(value: f64) -> Decimal {
    format!("{value:.2}")
        .parse::<Decimal>()
        .unwrap_or_else(|_| Decimal::from(0))
}

#[allow(clippy::too_many_arguments)]
pub async fn apply_convert_invoice_payment(
    invoice_id: Uuid,
    invoice_number: &str,
    payment_date: &str,
    user_id: Uuid,
    user_name: &str,
    use_balance: Option<bool>,
    balance_amount: Option<f64>,
    payment_splits: Option<Vec<PaymentSplitRequest>>,
    max_amount: Decimal,
) -> Result<(), String> {
    let balance = if use_balance == Some(true) {
        decimal_from_f64(balance_amount.unwrap_or(0.0).max(0.0))
    } else {
        Decimal::from(0)
    };
    let mut splits = payment_splits.unwrap_or_default();
    let mut total = balance.clone();
    for split in &mut splits {
        if let Some(amount) = &split.amount {
            total = total + amount.clone();
        }
        let missing_reference = split
            .reference_number
            .as_deref()
            .map(str::trim)
            .map(str::is_empty)
            .unwrap_or(true);
        if split.payment_method_id.is_some() && missing_reference {
            split.reference_number = Some(invoice_number.to_owned());
        }
    }
    if balance > Decimal::from(0) {
        splits.push(PaymentSplitRequest {
            payment_method_id: None,
            amount: Some(balance.clone()),
            reference_number: None,
            voucher_index: None,
        });
    }
    if total <= Decimal::from(0) {
        return Ok(());
    }
    if total > max_amount {
        return Err("El monto pagado no puede superar el total de la factura".into());
    }
    let request = PayInvoiceRequest {
        payment_method_id: None,
        reference_number: Some(invoice_number.to_owned()),
        payment_date: Some(payment_date.to_owned()),
        amount: Some(total),
        use_balance: Some(balance > Decimal::from(0)),
        balance_amount: Some(balance),
        notes: Some(format!("Pago al generar la factura {invoice_number}")),
        justificante: None,
        justificantes: None,
        payment_splits: Some(splits),
    };
    PayInvoiceUseCase::new()
        .execute(invoice_id, request, user_id, user_name)
        .await
        .map_err(|error| error.to_string())?;
    Ok(())
}
